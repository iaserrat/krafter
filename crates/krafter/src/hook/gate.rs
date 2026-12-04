//! The three gates: before a push, after a commit, and at the end of a turn.

use super::MAX_CONTEXT;
use super::io::{context, event_name, mode, repo_ctx, truncate};
use crate::check;
use anyhow::Result;
use serde_json::{Value, json};

// Claude Code filters these hooks with `if`; Codex and pi do not, so the binary
// checks the Bash command itself. No command (a manual run) keeps the old behaviour.
const PUSH_COMMANDS: &[&str] = &["git push", "gh pr create"];
const COMMIT_PREFIX: &str = "git";
const COMMIT_WORD: &str = "commit";
const SEPARATORS: &[char] = &['&', ';', '|', '\n'];

fn segments(input: &Value) -> Option<Vec<&str>> {
    let command = input["tool_input"]["command"].as_str()?;
    Some(command.split(SEPARATORS).map(str::trim).collect())
}

fn is_push(input: &Value) -> bool {
    segments(input).is_none_or(|s| {
        s.iter()
            .any(|c| PUSH_COMMANDS.iter().any(|p| c.starts_with(p)))
    })
}

fn is_commit(input: &Value) -> bool {
    segments(input).is_none_or(|s| {
        s.iter()
            .any(|c| c.starts_with(COMMIT_PREFIX) && c.contains(COMMIT_WORD))
    })
}

pub(super) fn pre_push(input: &Value) -> Result<Option<Value>> {
    if !is_push(input) {
        return Ok(None);
    }
    let Some(ctx) = repo_ctx() else {
        return Ok(None);
    };
    let args = check::Args::default();
    let doc = check::document(&args, &ctx)?;
    let gate = doc["gate"].as_str().unwrap_or("pass");
    let blocking = gate == "fail";
    if mode() == "block" && blocking {
        return Ok(Some(json!({
            "hookSpecificOutput": {
                "hookEventName": event_name("pre-push"),
                "permissionDecision": "deny",
                "permissionDecisionReason": truncate(
                    &format!(
                        "krafter check found blocking problems before this push:\n{}\nResolve them, or record an intended one with `krafter accept <id> --reason '<why>'`.",
                        check::brief(&doc)
                    ),
                    MAX_CONTEXT,
                ),
            }
        })));
    }
    if mode() == "block" || gate == "pass" {
        return Ok(None);
    }
    Ok(Some(context(
        "pre-push",
        &format!("{}\nrun /krafter:check before pushing.", check::brief(&doc)),
    )))
}

pub(super) fn post_commit(input: &Value) -> Result<Option<Value>> {
    if mode() == "off" || !is_commit(input) {
        return Ok(None);
    }
    let Some(ctx) = repo_ctx() else {
        return Ok(None);
    };
    let branch = repo::Ctx {
        repo: ctx.repo.clone(),
        base: ctx.base.clone(),
        scope: repo::Scope::Branch,
    };
    let args = check::Args::default();
    let doc = check::document(&args, &branch)?;
    if doc["gate"].as_str().unwrap_or("pass") == "pass" {
        return Ok(None);
    }
    // One report per finding per session, keyed on the finding id.
    let mut first = false;
    for id in check::ids(&doc) {
        first |= repo::session::first_report(&id);
    }
    let _ = ctx;
    if !first {
        return Ok(None);
    }
    eprintln!("{}", check::brief(&doc));
    std::process::exit(2);
}

pub(super) fn stop(input: &Value) -> Result<Option<Value>> {
    if mode() != "block" || input["stop_hook_active"] == true {
        return Ok(None);
    }
    let Some(ctx) = repo_ctx() else {
        return Ok(None);
    };
    let session = repo::Ctx {
        repo: ctx.repo,
        base: ctx.base,
        scope: repo::Scope::Session,
    };
    let args = check::Args::default();
    let doc = check::document(&args, &session)?;
    if doc["gate"].as_str().unwrap_or("pass") != "fail" {
        return Ok(None);
    }
    Ok(Some(json!({
        "decision": "block",
        "reason": format!(
            "krafter measured fail-level findings in this session's changes:\n{}",
            check::brief(&doc)
        ),
    })))
}
