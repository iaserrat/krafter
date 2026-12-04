<div align="center">
<pre>
█ █ █▀▄ █▀█ █▀▀ ▀█▀ █▀▀ █▀▄
█▀▄ █▀▄ █▀█ █▀▀  █  █▀▀ █▀▄
▀ ▀ ▀ ▀ ▀ ▀ ▀    ▀  ▀▀▀ ▀ ▀
</pre>
</div>

<p align="center"><b>No measurement, no finding.</b></p>

krafter is a plugin for [Claude Code](https://claude.com/claude-code), Codex and pi. Most review
tooling hands you opinions; krafter hands you measurements. Each skill runs a
bundled Rust tool against your branch and grounds every finding in a real number
at a real `file:line`. If it can't measure it, it doesn't report it.

krafter is part of [Anomic](https://anomic.dev).

---

## Philosophy

- **Measure before you judge.** Subjective calls are fine once the evidence under
  them is deterministic and reproducible across runs.
- **Every finding cites a `file:line`.** No measurement, no finding.
- **It reports, you decide.** krafter assesses and proves; it never edits or
  patches your code.

## Skills

### ✅ check — is this ready to merge?

Runs all three measurements at once, verifies the candidates in parallel, and
answers merge, merge with follow-ups, or fix first. Points to the full review
where a signal needs depth.

### 🔬 quality — did this change make the code worse?

`krafter quality` (part of the bundled Rust binary) measures the diff and ranks the findings:

- Per-function complexity deltas, scored against the rest of the repo
- Churn × complexity hotspots
- Branch-introduced duplication
- Co-change coupling that got dropped

**Use it for:** PR quality gates, "what got more complex," "where's the risky
code," reproducible maintainability assessments.
**Not for:** style nits, formatting, or applying the fixes. It assesses, never
fixes.

### 🗡️ red-team — is this change exploitable?

`krafter red-team` (part of the bundled Rust binary) treats the diff as hostile and finds the path an
attacker would actually walk:

- Black box first: what's exposed with no access
- White box: confirm exploitability against the source
- Chain the weak spots into a kill chain to the crown jewels
- Prove it against a local instance where possible

**Use it for:** security review of a PR, "is this branch secure," "find the
security holes," exploit-first threat assessment.
**Not for:** systems you are not authorized to test, or patching the holes. It
reports, never fixes.

### 📐 contract — does this change break its callers?

`krafter contract` (part of the bundled Rust binary), built on tree-sitter, extracts the branch's full
public contract and diffs it against the base, flagging only real shape changes:

- Public functions, methods, types, fields, variants, and constants removed, or
  narrowed below public
- Signatures changed: a param or field type added/removed/retyped, the return
  changed, a rename
- New public surface (additive — a minor bump, not a break)
- One overall semver call (major / minor / none), each finding proved by a
  `before → after` signature
- Optional CI gate: `--fail-on major` exits non-zero on a breaking change, with a
  `--baseline` for accepted breaks

Formatter-proof: reformatting, reordering members, and body rewrites never flag —
only a real token change surfaces. Reads contracts from Rust,
TypeScript/JavaScript, Python, and Go.

**Use it for:** "is this a breaking change," "will this break callers," "what
semver bump does this PR need," public API review, a merge gate.
**Not for:** patching the break, or languages outside the four (reported
unmeasured). It reports, never fixes.

## Install

Run one installer on macOS, Linux, or WSL:

```sh
curl -fsSL https://anomic.dev/krafter | sh
```

It detects Claude Code, Codex and pi on your `PATH`, asks which to install for, and uses each agent's own plugin installer to download the source. It builds the Rust binary synchronously, checks that `krafter --version` matches the plugin, and writes a `krafter` shim to `~/.krafter/bin`. If that directory is not on your `PATH`, it prints the line to add; it never edits shell rc files. Rerun it to update.

For unattended installation, name the agents explicitly:

```sh
curl -fsSL https://anomic.dev/krafter | sh -s -- codex claude
```

To inspect the script before running it:

```sh
curl -fsSL https://anomic.dev/krafter -o install.sh
sh install.sh
```

You need an agent CLI, Git, Rust ([rustup](https://rustup.rs)) and a C compiler. The first build takes a few minutes.

Hosts differ in which hooks run:

- Claude Code runs every hook.
- Codex runs the skills and the session, prompt, push, commit and stop hooks. The after-edit hook is not expected to run: Codex edits through `apply_patch`, which its `Edit|Write|MultiEdit` matcher does not name.
- pi runs every hook through a small extension.

### Claude Code marketplace

To install in Claude Code only, add krafter as a marketplace:

```
/plugin marketplace add iaserrat/krafter
/plugin install krafter@krafter
```

The plugin puts a `krafter` command on Claude's PATH. No prebuilt binary is shipped: the first skill run builds it from source into `~/.krafter`, which needs the Rust toolchain and a C compiler, and takes a few minutes once.

## Usage

krafter works on uncommitted work, a branch, a commit range or a PR. Ask in
plain language, or name the reviewer:

```
/krafter:check            is this ready to merge?
/krafter:quality          did this make the code worse?
/krafter:contract         is this a breaking change? what semver bump?
/krafter:red-team         is this exploitable?
```

### Hooks

With the default `hook_mode` of `context`, krafter also works without being asked:

| When | What happens |
|---|---|
| Session start | Builds the binary in the background on first use. |
| You ask for a review | Points Claude at the matching skill. |
| Claude edits a file | Reports a public API break, a function pushed above the repo's p95 complexity, or a new route or sink, at most once each. |
| `git commit` | Checks the branch in the background and wakes Claude only if something needs attention. |
| `git push`, `gh pr create` | Checks the branch first and tells Claude what fails. |

`block` also refuses the push, the PR and the end of a turn while unaccepted
failures remain; `off` disables hooks. Accept an intended finding with
`krafter accept <id> --reason '...'` (recorded in `.krafter/accepted`).

The CLI contract every skill, agent and hook drives is in
[CLI-CAPABILITIES.md](CLI-CAPABILITIES.md): output shapes, exit codes, and the
limit past which each command reports "unmeasured" instead of guessing.

## Layout

```
krafter/
├── .claude-plugin/              Claude Code manifest (with hook_mode and open_report options) and marketplace
├── .codex-plugin/               Codex manifest; Codex reads the same skills and hooks/hooks.json
├── package.json, pi/            pi package and the extension that sends pi's events to `krafter hook`
├── install.sh                   the installer behind `curl -fsSL https://anomic.dev/krafter | sh`
├── bin/krafter                  launcher on Claude's PATH; builds the binary, never blocks a hook
├── hooks/hooks.json             session start, prompt routing, post-edit, commit, push and stop hooks
├── skills/                      check, quality, contract, red-team (each with references/)
├── agents/                      quality-verifier, contract-verifier, attack-hypothesizer, taint-tracer
├── evals/                       trigger sets and `claude plugin eval` cases
├── CLI-CAPABILITIES.md          the CLI contract: measurements, output shapes, limits
├── docs/index.html              the project page
├── crates/                      the Rust workspace behind `krafter`
├── CHANGELOG.md
└── LICENSE
```

## License

[MIT](LICENSE) © Ismael Serratos
