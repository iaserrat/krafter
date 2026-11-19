# krafter CLI: capabilities the plugin relies on

The skills, agents and hooks in this repository are written against the CLI described here. It is the contract: what each command measures, the exact output shape, the exit codes, and the limit past which it stops measuring and says so.

## Contents

1. [Summary](#1-summary)
2. [Conventions shared by every command](#2-conventions-shared-by-every-command)
3. [Scope](#3-scope)
4. [`krafter check`](#4-krafter-check)
5. [Hooks](#5-hooks)
6. [Accepted findings](#6-accepted-findings)
7. [Reports](#7-reports)
8. [`krafter quality`](#8-krafter-quality)
9. [`krafter contract`](#9-krafter-contract)
10. [`krafter red-team`](#10-krafter-red-team)
11. [Verification](#11-verification)

## 1. What the binary provides

| Capability | Used by |
|---|---|
| `--scope` on quality, contract, red-team, check, diff (worktree, staged, branch, session, commit, range, paths, pr) | all skills, hooks |
| `krafter scope <skill> [args]` | every SKILL.md |
| `krafter diff` | red-team pitfall catalog |
| `krafter check` | check skill, pre-push hook |
| `krafter hook session-start\|user-prompt\|post-edit\|post-commit\|pre-push\|stop` | hooks/hooks.json |
| Stable finding `id` and `accepted` flag on every candidate | all skills, hooks |
| `krafter accept` and `.krafter/accepted` | all skills, hooks |
| `krafter report path\|render` | all report-writing skills |
| `quality assess`, `metrics`, `delta`, `hotspot`, `calibrate`, `dup`, `coupling` | quality skill, quality-verifier |
| `quality lint` | quality skill |
| `quality languages` (the true supported list) | `krafter scope` |
| Calibration cache | hooks |
| `contract assess`, `surface`, `surface --rev <ref>` | contract skill |
| `contract` public reachability (`public`, `exported_via`) | contract skill, contract-verifier |
| `contract` `detail` sub-codes and per-language `breaking` | contract skill, contract-verifier |
| `contract` `RENAMED` | contract skill |
| `contract callers` | contract-verifier |
| `contract` `version_check` | contract skill, check |
| `contract` `SCHEMA_CHANGED` (OpenAPI JSON, GraphQL, protobuf) | contract skill |
| `red-team` probes (recon … hostheader) | red-team skill |
| Help text for every `red-team` subcommand and flag | red-team skill |
| `red-team triage` | red-team, check, hooks |
| `red-team trace` | taint-tracer |
| `red-team identities` | red-team skill |
| `red-team up` | red-team skill |
| `red-team observe` | red-team skill |
| `red-team ledger` and `--finding` | red-team skill |
| `--mutating` guard | red-team skill |
| `red-team smuggle --pipeline` | red-team skill |

## 2. Conventions shared by every command

- **Output.** JSON on stdout by default; `--format md` for Markdown meant for a person or a report; `--format brief` for at most ten lines meant for hook context. Progress and errors go to stderr. Every JSON document has `schema` (`krafter.<group>.<command>/v<N>`).
- **Exit codes.** `0` success, including findings in report-only mode. `1` error. `2` a gate tripped (`--fail-on`, `ledger check`, `check --fail-on`).
- **Finding ids.** Every candidate, clone, coupling miss, contract change, surface item and ledger row has `id`: the group prefix (`q`, `c`, `s`, `r`) and the first 10 hex digits of SHA-256 over `group\0reason\0path\0symbol`. Line numbers are excluded so an id survives edits that move code. Every candidate also has `accepted: bool` (section 6).
- **Determinism.** Same repository state, scope and flags give byte-identical output. No wall clock and no sampling in results; sorting is total.
- **Never guess.** A file the command cannot read is listed in `unmeasured` with a reason; a file it read lossily has `parse_ok: false`.
- **Speed budgets** on a 100k-line repository with warm caches: `scope` under 300 ms, `hook post-edit` under 500 ms, `hook user-prompt` under 50 ms, `check` under 10 s.

## 3. Scope

### 3.1 `--scope`

Accepted by `quality`, `contract`, `red-team triage`, `check` and `diff`, as a group flag before the subcommand (`krafter quality --scope worktree assess`). `--base` stays and sets the base for the modes that need one.

| Value | Before side | After side |
|---|---|---|
| `worktree` (default) | merge-base of `--base` and `HEAD` | working tree, including uncommitted changes and untracked files that are not ignored |
| `staged` | `HEAD` | the index |
| `branch` | merge-base of `--base` and `HEAD` | `HEAD` |
| `session` | the commit recorded by `hook session-start` for `$CLAUDE_SESSION_ID`, else `HEAD` | working tree |
| `commit:<rev>` | `<rev>^` | `<rev>` |
| `range:<a>..<b>` | merge-base of `a` and `b` | `b` |
| `pr:<n>` | the PR's base branch, fetched | the PR's head, fetched into `refs/krafter/pr/<n>`; needs `gh` |
| `paths:<glob>[,<glob>…]` | merge-base, limited to the paths | working tree, limited to the paths |

Why: the plugin runs mid-session, when the work is uncommitted. Today every command sees only committed `base...HEAD`, so a hook or a skill run before the first commit measures nothing.


### 3.2 `krafter scope <skill> [args…]`

Every SKILL.md starts with `` !`krafter scope <skill> $ARGUMENTS || true` ``, so its output is the first thing Claude reads when a skill loads. It replaces the recon and base-detection boilerplate the skills used to repeat.

- `<skill>`: `check`, `quality`, `contract` or `red-team`; selects which coverage lines to print.
- `args`: the user's slash-command arguments. A git ref sets `--base`; `pr:<n>` sets the PR scope; anything that names existing paths sets `paths:`.
- Output: Markdown, at most 40 lines:

```markdown
**Scope:** `--scope worktree --base main` · repo `krafter` · branch `feat/x` · merge-base `9072739`
**Changed:** 7 files (+212 −40), 2 uncommitted
**Measurable by krafter quality:** 5 (rust 4, typescript 1) · **unmeasured:** `docs/a.md`, `Dockerfile`
**Measurable by krafter contract:** 3 · package kind `library` (crate `tally`, published) · entry points `src/lib.rs`
**Version:** base `1.2.0`, head `1.2.0`
**Attack surface (triage):** 2 entry points, 1 sink changed
**Accepted findings:** 3 in `.krafter/accepted`
**krafter:** 0.2.0 · calibration cache warm
```

- Never fails: outside a git repository it prints one line saying so and exits 0.

### 3.3 `krafter diff`

Prints the unified diff of the scope (`--scope`, `--base` as above), for the pitfall catalog's `krafter diff | grep -nE '<pattern>'` probes.

## 4. `krafter check`

One call that the check skill and the pre-push hook use. Runs `quality assess` (top 10), `quality dup`, `quality coupling`, `contract assess` and `red-team triage` on the scope, and adds a gate per section.

```json
{
  "schema": "krafter.check/v1",
  "scope": {"mode": "worktree", "base": "main", "merge_base": "9072739"},
  "quality":  {"gate": "warn", "candidates": [/* quality assess candidates */], "dup": [], "coupling": []},
  "contract": {"gate": "fail", "semver_impact": "major", "version_check": {/* 9.6 */}, "candidates": []},
  "surface":  {"gate": "warn", "entry_points": [], "sinks": [], "trust_boundaries": []},
  "unmeasured": []
}
```

Gate rules (unaccepted findings only):

- `quality`: `fail` for a regression above the repo p95 in a hotspot; `warn` for any other `REGRESSION_ABOVE_P95`, `NEW_COMPLEXITY_HIGH`, a clone of more than 20 lines, or a coupling miss with confidence ≥ 0.6; else `pass`.
- `contract`: `fail` when `version_check.status` is `INSUFFICIENT`; `warn` for any breaking public candidate; else `pass`.
- `surface`: `warn` when a changed entry point is reachable below admin or a changed sink takes request input; else `pass`.

`--fail-on warn|fail` exits 2 when any section reaches it. `--format brief` prints at most ten lines for hooks.

## 5. Hooks

`hooks/hooks.json` calls `${CLAUDE_PLUGIN_ROOT}/bin/krafter hook <event>`. The launcher already returns at once for every hook when the binary is not built, and starts a background build on `session-start`. Everything below is the binary's job.

### 5.1 Protocol

- Read the hook JSON from stdin. Write the response JSON to stdout. Exit 0 in every case except the documented exit 2 of `post-commit`. A crash, timeout or parse error must end in "nothing to say", never a broken session.
- Mode: `CLAUDE_PLUGIN_OPTION_HOOK_MODE` (`off`, `context`, `block`; default `context`). `off` prints nothing for every event.
- State: `$CLAUDE_PLUGIN_DATA/sessions/<session_id>.json` holding the session's base commit and the ids already reported. Written through a temporary file and rename. Files older than 30 days are deleted at `session-start`.
- Each finding id is reported at most once per session, across all hooks.
- Accepted findings (section 6) are never reported.
- Context text never exceeds 2,000 characters (the host caps fields at 10,000); at most five findings, then "and N more".
- Hooks receiving `agent_id` (a subagent's tool call) report findings but never route prompts.
- Every message names the skill that goes deeper, for example `/krafter:contract`.

### 5.2 `session-start`

- Record `HEAD` as the session base. Prune old session files.
- Start warming the calibration cache in the background (section 8.4) when it is cold for `HEAD`.
- In a git repository with at least one file krafter can measure, print `additionalContext` of at most 600 characters:

  > krafter is installed. For "ready to merge?" use krafter:check; for complexity or duplication krafter:quality; for breaking API changes or semver krafter:contract; for security of new routes, auth or input handling krafter:red-team. krafter hooks will report measured problems after edits, commits and before pushes.

- Outside a repository, print nothing.

### 5.3 `user-prompt`

Routes a prompt to the skill that serves it, the same way software-design's `hook/prompt.rs` does: a prompt matches an intent when it contains one of the intent's verb phrases and, when the intent lists nouns, one of its nouns as a whole word (plural `s` allowed). Intents are checked in order; the first match wins. Prompts starting with `/` get nothing.

| Order | Skill | Verb phrases (substring) | Nouns (whole word) |
|---|---|---|---|
| 1 | `krafter:red-team` | red-team, red team, pentest, pen-test, pen test, exploit, attack, threat model, threat-model, secure, security, vulnerab, injection, idor, ssrf, bypass, attacker, someone else's, other users, try to break | branch, pr, diff, change, endpoint, route, api, handler, webhook, upload, auth, login, controller, feature, flow |
| 2 | `krafter:contract` | breaking, break, backward compat, backwards compat, semver, major bump, minor bump, version bump, what version, downstream | branch, pr, diff, change, api, sdk, crate, package, library, export, function, field, type, endpoint, schema, release |
| 3 | `krafter:quality` | more complex, complexity, worse, maintainab, duplicat, copy-paste, copy paste, copied, tangled, risky, riskiest, hotspot, regression, forgot to update, forget to update | branch, pr, diff, change, code, function, file, module, service, commit, logic |
| 4 | `krafter:check` | ready to merge, ready to ship, good to merge, safe to merge, before i push, before i merge, before i open, pre-merge, pre merge, final check, sanity check, ship it, can we release | (none: the phrases are specific enough) |

Output: `additionalContext` "krafter: the `<skill>` skill serves this request. Before answering, load it with the Skill tool (skill "`<skill>`"): `<one-sentence reason>`." Design questions ("what methods should", "design the interface") match no intent; they belong to software-design.

The router favours precision: a missed prompt still has the skill description, a wrong route costs a wasted skill load. Check: run `evals/triggers/*.json` through the router. No `should_trigger: false` query may route anywhere, and at least 90% of `should_trigger: true` queries must route to their file's skill. A Python simulation of this table scores 47 of 48 positives and 0 of 17 negatives. The miss is "we're cutting 2.4 tomorrow, should it be 3.0 instead given what landed since the last tag"; the contract skill's description covers it.

### 5.4 `post-edit`

Input: PostToolUse for `Edit`, `Write`, `MultiEdit` (`tool_input.file_path`). Measures only the edited file against the session's merge base, and reports new findings:

- **contract**: a public symbol in the file was removed, renamed, or changed incompatibly (`breaking: true` after section 9.3 classification), with the in-repo caller count from `contract callers`.
  `krafter: src/lib.rs:5 removed public fn reset (REMOVED, major, 3 callers). Keep it with a deprecation, or accept the break with krafter accept c-1a2b3c4d5e. /krafter:contract for the full review.`
- **quality**: a function touched by the edit now sits above the repo's p95 cognitive complexity and went up, using the cached calibration.
- **surface**: the edit added an entry point (route, handler, webhook, GraphQL resolver) or a sink that takes request input (raw query, exec, outbound fetch, file path, template), per `red-team triage` rules on that one file.

Output: `hookSpecificOutput.additionalContext` with at most five lines. Nothing when there is nothing new.

### 5.5 `post-commit`

Registered with `if: "Bash(git*commit*)"` and `asyncRewake: true`, so it runs in the background and wakes Claude only when it exits 2.

- Run `krafter check --scope branch` against `HEAD` after the commit.
- Keep findings at `warn` or `fail` that this session has not reported.
- If any remain, print them in `--format brief` style on stderr and exit 2. Otherwise exit 0 with no output.
- Skip when the commit failed (input `tool_response` shows a non-zero exit) or `HEAD` did not move.

### 5.6 `pre-push`

Registered on PreToolUse with `if: "Bash(git push*)"` and `if: "Bash(gh pr create*)"`.

- Run `krafter check --scope branch`. Cache the result per `HEAD` sha so a retry is instant.
- `context` mode: when any section is `warn` or `fail`, return `hookSpecificOutput.additionalContext` with the brief summary and "run /krafter:check before pushing". Never deny.
- `block` mode: when any section is `fail`, return `hookSpecificOutput.permissionDecision: "deny"` with `permissionDecisionReason` listing the failing findings and how to resolve or `krafter accept` them. Otherwise allow silently.

### 5.7 `stop`

- `context` mode: no output.
- `block` mode, unless `stop_hook_active` is true: when the session's changes (`--scope session`) contain unaccepted `fail`-level contract or quality findings, return `{"decision": "block", "reason": …}` listing them.

## 6. Accepted findings

A team decides some findings are intended: a planned major break, a complex parser that is complex on purpose. One file records that, for every group.

- File: `.krafter/accepted` at the repository root, committed. One finding per line: `<id> <reason>`. `#` starts a comment. Lines sorted by id.
- `krafter accept <id> --reason '<text>'` adds a line (refuses an empty reason). `krafter accept --list` prints them as JSON with the matching current finding, or `stale: true` when no current finding has that id.
- Every command marks matching candidates `accepted: true`; gates and hooks ignore them; the headline numbers (`semver_impact`) still count them.
- `contract assess --baseline <file>` keeps reading its current `REASON path symbol` format.

## 7. Reports

- `krafter report path <skill>` prints `.krafter/reports/<skill>-<branch>-<YYYY-MM-DD>.md` (branch with `/` replaced by `-`), creates the directory, and makes sure `.krafter/.gitignore` contains `reports/`.
- `krafter report render <file.md> [--open]` writes one self-contained HTML file to `$TMPDIR/krafter/<basename>.html`, overwriting it, and prints the path. Layout: one readable column, a clear type hierarchy, monospace for `file:line`, measurements, signatures and commands, colour only for the verdict and the `MEASURED`/`CONSIDER` or severity labels; no external network requests (inline CSS, no CDN). `--open` runs `open` on macOS and `xdg-open` on Linux.

## 8. `krafter quality`

### 8.1 The measurement commands

`assess`, `metrics`, `delta`, `hotspot`, `calibrate`, `dup`, `coupling`, each with `--repo`, `--base`, `--scope` (section 3), and `id`/`accepted` on every candidate (sections 2 and 6).

### 8.2 `lint`

Runs the repository's own linters and keeps only diagnostics on changed lines.

- Detection from config files and manifests: clippy (`Cargo.toml`), eslint (`eslint.config.*`, `.eslintrc*`), ruff (`ruff.toml`, `[tool.ruff]`), golangci-lint (`.golangci.*`), rubocop (`.rubocop.yml`), phpstan (`phpstan.neon*`). Uses the project's own invocation when a package script or Makefile target exists.
- Output: `{linters: [{name, command, ran, exit_code, reason_if_skipped}], diagnostics: [{id, linter, rule, path, line, message, severity}]}`.
- Never installs a linter. A missing linter is `ran: false` with a reason.
- Parsers: clippy, eslint, ruff, golangci-lint. Rubocop and phpstan are detected from their config and reported with no parser rather than guessed from their text output.

### 8.3 `languages`

Prints the languages the quality engine parses, with extensions, answered by the engine. `krafter scope` composes this with the contract grammar list and the red-team rule table for the other groups — those tables live in their own crates, and making `quality` depend on both would invert the layering for one printout.

The quality engine is `rust-code-analysis`. It does **not** parse Go: measured, not assumed. Go is measured by `contract` (tree-sitter) and `red-team`, and `krafter scope` reports it as such.

### 8.4 Calibration cache

Hooks need the repo's percentile distribution in milliseconds. Store `calibrate` output at `$KRAFTER_HOME/cache/<repo-root-hash>/<commit>.json`; reuse the newest cache entry for an ancestor of `HEAD` when the exact commit is missing. `session-start` warms it in the background.

## 9. `krafter contract`

### 9.1 The measurement commands

`assess` (with `--fail-on`, `--baseline`), `surface --paths`, and `surface --rev <ref>`, which reads a file at a ref without a temporary copy. Both carry `--scope`, `id` and `accepted`.

### 9.2 Public reachability

Today a symbol is public when its own declaration says so. Callers see only what the package exports. Each candidate gets `public: bool` and `exported_via: <path:line of the export>`:

- Rust: reachable from `lib.rs` through `pub mod` and `pub use`; a `pub` item in a private module is not public unless re-exported. Trait-impl methods are public when the trait and the type are.
- TypeScript/JavaScript: `package.json` `exports`/`main`/`types` entry points, following `export { x } from`, `export * from` and barrel files.
- Python: the package's `__init__.py`, honouring `__all__`; names with a leading underscore are not public.
- Go: exported identifiers in packages outside `internal/`; multi-name `const`/`var` specs produce one symbol each.

`semver_impact` and `breaking` count only `public: true` candidates.

### 9.3 Change classification

`SIGNATURE_CHANGED` gets a `detail` code and `breaking` becomes language-aware:

| `detail` | Breaking in |
|---|---|
| `PARAM_ADDED_REQUIRED` | all |
| `PARAM_ADDED_OPTIONAL` (default value, `Option` with builder, `?`) | none |
| `PARAM_REMOVED` | all |
| `PARAM_RENAMED` | Python only (keyword callers) |
| `PARAM_REORDERED` | all |
| `TYPE_WIDENED` (parameter accepts more) | none |
| `TYPE_NARROWED` (parameter accepts less) | all |
| `RETURN_CHANGED` | all |
| `GENERIC_CHANGED` | all |
| `ASYNC_CHANGED` | all |
| `FIELD_ADDED_EXHAUSTIVE` (Rust struct without `#[non_exhaustive]`) | Rust |
| `VARIANT_ADDED_EXHAUSTIVE` (enum without `#[non_exhaustive]`) | Rust, TypeScript unions used in exhaustive switches |
| `FIELD_TYPE_CHANGED` | all |
| `MODIFIER_CHANGED` (`static`, `readonly`, `mut`) | all |


### 9.4 `RENAMED`

A `REMOVED` and an `ADDED` in the same module whose signatures are equal once the name is removed become one `RENAMED` candidate with `from` and `to`. Still breaking; the migration is mechanical.

### 9.5 `callers --symbol <qualified name>`

All call sites in the repository and its workspace members (Cargo workspace, npm/yarn workspaces, Go modules in the repo), resolved through imports and re-exports, not by name alone: `{symbol, callers: [{path, line, kind: call|import|impl|type_use, resolved: true|false}]}`. Unresolved name matches are listed with `resolved: false`.

### 9.6 Package kind and `version_check`

- `kind`: `library` when the manifest publishes (Cargo without `publish = false`, `package.json` without `"private": true`, `pyproject` with a build backend, a Go module imported by path), `service` when it ships a server entry point or OpenAPI/proto files, else `application`.
- `version_check`: `{base_version, head_version, declared_bump, required_bump, status: OK|INSUFFICIENT|NOT_APPLICABLE}`, from `Cargo.toml`, `package.json`, `pyproject.toml`, or the Go module major-version path. `0.x` versions use the convention that a breaking change bumps the minor version.

### 9.7 `SCHEMA_CHANGED`

Diff wire contracts found in the scope: OpenAPI 3 JSON (YAML is reported unmeasured: this build carries no YAML parser), GraphQL SDL, protobuf. Report removed operations, fields, enum values; changed types; newly required request fields; removed response fields. Same candidate shape, `kind: schema`, with `before`/`after` fragments.

### 9.8 ABI items

The README lists what each skill measures and makes no ABI claim, so there is nothing to measure and nothing to remove.

## 10. `krafter red-team`

### 10.1 The probes

`recon`, `callback`, `sweep`, `bopla`, `matrix`, `discover`, `params`, `fuzz`, `race`, `timing`, `sign`, `smuggle`, `jwt`, `cors`, `gql`, `headers`, `redirect`, `traverse`, `ssti`, `hostheader`, then the static side: `scan`, `triage`, `plan`, `ledger`, `identities`, `up`, `observe`, `trace`.

Every subcommand and flag prints a one-line description in `--help`, which is the flag authority the skill sends Claude to.

Ceiling: `scan` matches call-shaped text, so a repository that stores vulnerability patterns as strings — a rule table, including krafter's own — reports those definitions as sinks. Read the evidence line before believing the finding; the probe is what proves it.

### 10.2 `triage`

Static, no network. Takes `--scope`.

- `stack`: languages and frameworks.
- `auth_contexts`: each guard or middleware that authenticates or authorizes, with `path:line`.
- `routes`: the route table with method, path, handler `path:line`, and the guards applied in order. Frameworks: Express, Fastify, Next.js route handlers, NestJS, FastAPI, Django, Flask, Rails, Laravel, Spring, Gin, Echo, Axum, Actix.
- `changed`: each changed file and hunk classified as `entry_point`, `trust_boundary`, `sink` (raw query, exec, deserialization, outbound fetch, file path, template, mass assignment), or `data_exposure` (serializer, response shaping), with the lowest actor that reaches it (`unauth`, `user`, `elevated`, `admin`, `service`) and `id`.
- `unmeasured`: files in a framework it cannot read.

### 10.3 `trace --entry <path:line> --param <name>`

Static taint path from a handler input to the sinks it reaches, across function calls in the repository: `{hops: [{path, line, what}], sinks: [...], controls: [{path, line, kind: auth|ownership|validation|encoding}], alternate_routes: [], unresolved: [...], partial: bool}`. Partial results are allowed and flagged.

Ceiling: the call graph is built from definition names across tracked files, not through imports or types, so a like-named function elsewhere can appear as a hop. `unresolved` lists every edge it could not follow and every sink with no visible input on its line; `alternate_routes` is always empty until a queue/CLI entry analyser exists.

### 10.4 `identities`

- Lists seeded test users from seeders, fixtures, factories and compose files, with role and source `path:line`.
- `--login <name>` signs that user in against the confirmed-local instance using the seeded test credentials and stores the resulting headers as a profile in `$KRAFTER_HOME/redteam/profiles.toml`. Local hosts only; refuses credentials not found in the repository.
- Ceiling: the login is a JSON `POST {email, password}` to `--login-path` (default `/login`), and the profile keeps `set-cookie`/`authorization` response headers. A site that logs in with a form body or a different endpoint needs `--login-path` plus a hand-written profile.

### 10.5 `up`

Boots the repository's local stack from the compose file at the root (`docker-compose.yml`, `docker-compose.yaml`, `compose.yml`, `compose.yaml`), waits for an HTTP health response on a published port, and prints `base_url`. Requires `--mutating`.

Ceiling: compose only. A package script or Makefile target is not backgrounded — a tool that starts someone's dev server and forgets to stop it leaves a process behind. Boot those yourself and pass `--base-url`.

### 10.6 `observe --log <file|container> --pattern <regex>`

Tails an application log or `docker logs` and records the first matching line after a probe, as proof that input reached a sink without firing it.

### 10.7 `ledger` and `--finding`

The proof gate is the tool's, not the skill's prose:

- Global `--finding <id>` on every probe appends a row to `.krafter/redteam-ledger.json`: finding id, probe command, mechanism, verdict (`PROVEN`, `LIKELY`, `COULD-NOT-REPRODUCE`, `INCONCLUSIVE`), request/response excerpt, timestamp.
- `ledger add <id> --class <class> --severity <sev> --status NEEDS-DYNAMIC` records a finding from the white-box phase.
- `ledger block <id> --reason <text>` marks it BLOCKED; reasons outside the allowed set (no local instance, no non-destructive proof, user opted out) are refused.
- `ledger check` exits 2 while any critical/high finding or chain is `NEEDS-DYNAMIC`, or is PROVEN only by a mechanism other than the probe the class table names.
- `ledger --format md` prints the report table.

### 10.8 `--mutating`

`bopla`, `race`, `fuzz --mutate`, `smuggle`, `up`, and `matrix` with POST/PUT/PATCH/DELETE refuse to run without `--mutating`, and print the requests they would send with `--dry-run`.

### 10.9 `smuggle --pipeline`

Send the desync payload and the follow-up request on one connection, so a reflected canary confirms a queue poison instead of only flagging the vector.

## 11. Verification

`cargo xtask check` (rustfmt, clippy with `-D warnings`, the structural gates) and `cargo test --workspace` cover every command:
`crates/krafter/tests/cli/` drives `scope`, `check`, `accept`, `report`, `diff` and the six hooks
against a throwaway repository; `tests/quality/`, `tests/contract/` and `tests/red_team/` drive
the three groups. The prompt router is checked against `evals/triggers/`, and the
end-to-end skill cases run with `claude plugin eval . --scaffold --trust-plugin`.
