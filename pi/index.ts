// The pi adapter: pi reads no hooks.json, so this extension sends pi's events to
// `krafter hook <event>` with the JSON Claude Code would send, and maps the replies back.
import { spawn } from "node:child_process";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

const launcher = join(dirname(fileURLToPath(import.meta.url)), "..", "bin", "krafter");
// The binary keeps per-session state under CLAUDE_PLUGIN_DATA, whatever the host.
const data = join(process.env.KRAFTER_HOME ?? join(homedir(), ".krafter"), "pi");

interface Run {
  code: number | null;
  stdout: string;
  stderr: string;
}

/** Runs one hook event; a launch failure is an empty run, never an error. */
function hook(event: string, input: Record<string, unknown>, cwd: string, session: string): Promise<Run> {
  return new Promise((resolve) => {
    const child = spawn("sh", [launcher, "hook", event], {
      cwd,
      env: { ...process.env, CLAUDE_PLUGIN_DATA: data, CLAUDE_SESSION_ID: session },
      stdio: ["pipe", "pipe", "pipe"],
    });
    let stdout = "";
    let stderr = "";
    child.stdout.on("data", (chunk) => (stdout += chunk));
    child.stderr.on("data", (chunk) => (stderr += chunk));
    child.on("error", () => resolve({ code: null, stdout: "", stderr: "" }));
    child.on("close", (code) => resolve({ code, stdout, stderr }));
    child.stdin.end(JSON.stringify({ cwd, session_id: session, ...input }));
  });
}

function reply(run: Run) {
  try {
    return run.stdout.trim() ? JSON.parse(run.stdout) : undefined;
  } catch {
    return undefined;
  }
}

export default function krafter(pi: ExtensionAPI) {
  // Like Claude Code's `stop_hook_active`: one forced continuation per prompt.
  let continued = false;
  // pi has no session-start context slot; it rides on the first prompt instead.
  let pending: string | undefined;

  pi.on("session_start", async (_event, ctx) => {
    const session = ctx.sessionManager.getSessionId();
    const doc = reply(await hook("session-start", {}, ctx.cwd, session));
    if (doc?.systemMessage) ctx.ui.notify(doc.systemMessage, "info");
    pending = doc?.hookSpecificOutput?.additionalContext;
  });

  pi.on("before_agent_start", async (event, ctx) => {
    if (event.messageType !== "user") return;
    continued = false;
    const session = ctx.sessionManager.getSessionId();
    const doc = reply(await hook("user-prompt", { prompt: event.prompt }, ctx.cwd, session));
    const context = [pending, doc?.hookSpecificOutput?.additionalContext].filter(Boolean).join("\n\n");
    pending = undefined;
    if (context) return { message: { customType: "krafter", content: context, display: false } };
  });

  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "bash") return;
    const session = ctx.sessionManager.getSessionId();
    const input = { tool_name: "Bash", tool_input: { command: event.input.command } };
    const out = reply(await hook("pre-push", input, ctx.cwd, session))?.hookSpecificOutput;
    if (out?.permissionDecision === "deny") return { block: true, reason: out.permissionDecisionReason };
  });

  pi.on("tool_result", async (event, ctx) => {
    if (event.isError) return;
    const session = ctx.sessionManager.getSessionId();
    let text: string | undefined;
    if (event.toolName === "edit" || event.toolName === "write") {
      const input = { tool_input: { file_path: event.input.path } };
      text = reply(await hook("post-edit", input, ctx.cwd, session))?.hookSpecificOutput?.additionalContext;
    } else if (event.toolName === "bash") {
      // post-commit reports by exit code 2 and stderr, not JSON.
      const input = { tool_name: "Bash", tool_input: { command: event.input.command } };
      const run = await hook("post-commit", input, ctx.cwd, session);
      if (run.code === 2) text = run.stderr.trim();
    }
    if (text) {
      return {
        content: [...event.content, { type: "text" as const, text }],
        structuredContent: event.structuredContent,
      };
    }
  });

  pi.on("agent_before_settle", async (_event, ctx) => {
    const session = ctx.sessionManager.getSessionId();
    const doc = reply(await hook("stop", { stop_hook_active: continued }, ctx.cwd, session));
    if (doc?.decision !== "block") return;
    continued = true;
    return {
      entries: [{ type: "custom_message" as const, customType: "krafter", content: doc.reason, display: true }],
      continue: true,
    };
  });
}
