# Changelog

All notable changes to krafter are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project aims to
adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1] - 2026-12-04

### Added

- **`scripts/check-codex-hooks.sh`**: proves Codex runs krafter's hooks, in a
  throwaway Codex home built from HEAD. `setup`, approve the hooks once in the
  TUI it names, then `run`; it logs every hook call through `KRAFTER_BIN`.

### Changed

- **`krafter red-team timing`**: decides with a sign test on back-to-back A/B
  pairs (order alternated) instead of comparing two medians. Load slows both
  halves of a pair, so a busy machine no longer hides a real difference; the
  output adds `pairs.a_slower` and `pairs.b_slower`.
- **`krafter red-team scan`**: SQL sinks decide from the code, not from a list of
  receiver names. Go `Query`/`Exec` on any receiver is a sink unless the
  receiver is a `*gin.Context`, `echo.Context` or `*fiber.Ctx` parameter; JS
  `.execute` counts in a file that imports a SQL client (`pg`, `mysql2`, `knex`,
  ...). `repo.Query(q)` and `store.Exec(q)` are flagged again.

## [0.4.0] - 2026-12-04

### Added

- **Codex and pi**: `.codex-plugin/plugin.json` and a pi package (`package.json`,
  `pi/index.ts`) load the same skills and hooks. Skills say how to run
  `krafter scope` on hosts that do not run the `!` line.
- **`install.sh`**: `curl -fsSL https://anomic.dev/krafter | sh` installs or
  updates krafter for Claude Code, Codex and pi, builds the binary once, checks
  its version, and writes a `krafter` shim to `~/.krafter/bin`.
- **Release**: one version in `crates/krafter/Cargo.toml`, the three plugin
  manifests and the changelog, enforced by a test; `.claude/skills/release`
  bumps them together. CI runs the checks, shellcheck, the Agent Skills
  validator, the pi extension load and plugin validation.
- **Docs**: `docs/index.html`, the project page.
- **Update notice**: session start says when a newer krafter is on main
  (checked at most daily, in the background; offline it says nothing).
- **`krafter red-team scan`**: an `xss` rule for request input rendered through
  `dangerouslySetInnerHTML`; Go and JS `sql_injection` catch a query built in a
  variable and passed by name. A labeled corpus test pins the scanner's output.
- **Probe oracle table**: every class probe is tested against a vulnerable
  target, a safe one and a closed port.

### Removed

- **`krafter red-team`**: `traverse`, `ssti`, `hostheader`, `identities`, `up`
  and `observe`, which had no integration tests. Path traversal and template
  injection are proven with `fuzz --payloads traversal|ssti --match-substr`;
  host header injection is a manual step in `plan`.

### Changed

- **Hooks**: `pre-push` and `post-commit` read the Bash command and act only on
  `git push`, `gh pr create` or `git … commit`, so hosts without hooks.json `if`
  filters do not run a check on every shell command.
- **Skills**: `when_to_use` is merged into `description` and `argument-hint`
  is dropped, so the skills pass the Agent Skills specification and Codex and pi
  see the trigger text.
- **`krafter --version`** reports the crate version instead of `dev`.
- **`krafter red-team ledger`**: the ledger reads each probe's `status` field
  instead of matching verdict prose; a missing status is `INCONCLUSIVE`. A
  critical/high row closes only when its class's own probe records `PROVEN` or
  `COULD-NOT-REPRODUCE` (or `LIKELY` where that is the class ceiling); manual
  classes close with the new block reason `manual-only`. `ledger add` refuses a
  probe status and a class outside the attack table. A row keeps its class
  probe's verdict against another probe's result or an INCONCLUSIVE run.
- **`krafter red-team headers`**: `PROVEN` requires a cookie missing a flag;
  missing security headers alone are `LIKELY`.
- **`krafter red-team callback`**: records `PROVEN` only for a request carrying
  `--canary` (default `rtk-canary`).
- **`krafter red-team scan`**: function scope, statement extent and assignments
  come from tree-sitter; a `path.basename`-sanitized copy is no longer reported.

### Fixed

- **`krafter red-team`**: `--dry-run` no longer requires `--mutating`;
  `$KRAFTER_HOME/redteam.toml` is read as the documented config fallback; fuzz
  state is no longer saved empty on a serialization error. Probes no longer
  report safety from transport errors: `sweep` counted them as denials, `jwt`
  cleared a target whose control token was never rejected, `smuggle` reported no
  smuggling when every technique errored, `bopla` cleared a field on a failed
  read or a value already present, and `fuzz --match-substr` searched only a
  240-character snippet without subtracting the baseline. `discover` retries a
  path that got no response once, lists any still unanswered under `unreached`,
  and reports INCONCLUSIVE instead of a clean result. `scan`'s SQL rules no
  longer fire on gin `c.Query(k)` or a non-database `.execute(x)`: Go
  `Query`/`Exec` and JS `.execute` (bare, template-literal or concatenated
  argument) need a database-like receiver (`db`, `conn`,
  `pool`, `tx`, ...). `matrix` reports INCONCLUSIVE when any cell got no
  response (each cell carries its `error`) instead of a clean result.
  `callback` serves each connection on its own thread instead of tiny_http,
  whose thread pool could leave a new connection queued behind idle keep-alive
  connections until the client timed out, losing the hit.

## [0.3.0] - 2026-11-19

### Added

- **`--scope` on every repo group** (`worktree`, `staged`, `branch`, `session`,
  `commit:<rev>`, `range:<a>..<b>`, `paths:<glob>`, `pr:<n>`). Both sides of
  every comparison are named, so an uncommitted change is measurable and the
  working tree is never assumed clean.
- **`krafter scope <skill>`**: the preamble each SKILL.md loads — scope, changed
  files, what each group can measure, package kind, versions, attack surface,
  accepted findings, binary version.
- **`krafter check`**: quality, contract and attack surface in one document with
  one gate per section, `--fail-on warn|fail`, `--format json|md|brief`.
- **`krafter accept`** and `.krafter/accepted`: recorded findings leave every
  gate and hook while staying in the report; `--list` marks stale entries.
- **`krafter report path|render`**: the Markdown path a skill writes, and one
  self-contained HTML file (inline CSS, no network) rendered with
  `pulldown-cmark`.
- **`krafter diff`** and **`krafter hook <event>`**: the six hook entry points,
  the prompt router (verified against `evals/triggers`), the session state file
  and the pre-push/pre-commit gates.
- **`krafter quality lint|languages`** and the calibration cache under
  `$KRAFTER_HOME/cache/`.
- **`krafter contract`**: public reachability (`public`, `exported_via`),
  `detail` sub-codes with language-aware `breaking`, `RENAMED`, `callers`,
  `version_check`, `SCHEMA_CHANGED` for OpenAPI JSON, GraphQL and protobuf, and
  `surface --rev`.
- **`krafter red-team`**: `trace`, `identities`, `up`, `observe`,
  `smuggle --pipeline`, group-level `--scope`, and help text for every command
  and flag.
- Stable finding ids (`q-`, `c-`, `s-`, `r-`: group, reason, path, symbol,
  occurrence) on every candidate, and `accepted` everywhere gates look.
- **New `krafter:check` skill**: one pre-merge verdict across quality, contract
  and attack surface.
- **New agents** that verify candidates in parallel: `quality-verifier`,
  `contract-verifier`, `attack-hypothesizer`, `taint-tracer`.
- **Hooks** (`hooks/hooks.json`): prompt routing, post-edit findings, a
  background commit check that wakes Claude only on problems, a pre-push / pre-PR
  gate, and a `block` mode. Set with the `hook_mode` option (`off`, `context`,
  `block`); `open_report` makes the HTML report optional.
- **Evals**: trigger sets in `evals/triggers/` and `claude plugin eval` cases.

### Changed

- **Skills renamed to match the CLI groups**: `quality-branch`, `contract-branch`
  and `red-team-branch` are now `krafter:quality`, `krafter:contract` and
  `krafter:red-team`. Descriptions lead with what the skill does and move the
  trigger phrases into `when_to_use`. Each skill loads `krafter scope` output
  instead of repeating base-detection commands.
- **One `krafter` binary replaces the three per-skill binaries**, with one
  command group per skill: `krafter quality <cmd>`, `krafter contract <cmd>`,
  `krafter red-team <cmd>`. Every subcommand keeps its flags and JSON output;
  group flags (`--repo`/`--base`, `--config`/`--auth`/...) go after the group
  word. A flag from another group is now rejected instead of ignored.
- **The plugin ships `bin/krafter`**, which Claude Code puts on the Bash tool's
  PATH. It builds the binary from the plugin's source into `~/.krafter` on first
  use, so the tool runs when the plugin is installed.
- **Rust workspace** at the repo root (virtual manifest, flat `crates/`):
  `krafter` (binary + all integration tests), `repo` (git access and the
  guarded source reader), `quality`, `contract`, `redteam`. Toolchain pinned to
  Rust 1.100.0, edition 2024.
- `contract` moves to tree-sitter 0.25, the version `rust-code-analysis`
  already links; both compile into one binary.
- The red-team config lives at `~/.krafter/redteam.toml` (outside the repo,
  since it holds auth headers); the example ships in `skills/red-team/`.
- **red-team SKILL.md cut from 603 to 116 lines**; the probe table moved to
  `references/probes.md`, the playbook to `references/playbook.md`.
- **The launcher never blocks a hook**: `session-start` starts the build in the
  background; other commands wait for a running build instead of failing.
- `cargo xtask check` runs rustfmt, clippy with `-D warnings`, and the
  structural gates (100-line files, module directories, no magic literals, no
  positional contracts, red-team negative-control coverage) across the
  workspace. Per-toolkit Makefiles and gate scripts are gone.
- `CLI-CAPABILITIES.md` is the reference for what the binary guarantees: the
  exact output contract, exit codes, finding ids, hooks and limits of every
  group.
- Removed the per-skill `README.md` files.

### Fixed

- Two findings of one class in one file no longer share an id.
- `weak_crypto`, `hardcoded_secret`, `insecure_random` and `weak_tls` are manual
  steps, not "proven" by an unrelated probe.
- `krafter diff | grep` no longer panics on a closed pipe.
- Every JSON schema is `krafter.<group>.<command>/v<N>`.
- A package that does not declare `publish = false` is measured as published, so
  `version_check` applies to a single-crate repository instead of reporting
  `NOT_APPLICABLE`.
- A `paths:` scope counts the untracked files inside the filter, as its after
  side already did.

## [0.1.3] - 2026-06-19

### Added

- **Browser-ready HTML report view in all three skills.** After writing the
  Markdown report, each skill now renders a single self-contained HTML file in a
  minimal editorial style (**Tailwind** via the Play CDN), saves it to a stable
  `/tmp/<skill>-<branch>.html` path — overwritten on rerun so reruns refresh
  rather than accumulate — and opens it in the browser (`open` / `xdg-open`). The
  Markdown report in the repo root remains the source of record.

### Changed

- **Brought all three skills to structural parity on toolkit provisioning.** The
  toolkit build now lives in **Phase 0 (Recon)** in every skill, with the identical
  idempotent step `test -x toolkit/target/release/<bin> || (cd toolkit && make setup)`.
  Previously `red-team-branch` deferred the `rtk` build to Phase 3 (finding-gated)
  and offered a "build-free path" in Phase 0a as an equal option — so on a branch
  assessed clean in-branch the agent would skip the toolkit and fall back to
  hand-rolled `curl`. The build is now hoisted to Phase 0a and the manual
  `docker ps`/`lsof` recon is demoted to a true fallback (only when Rust is
  unavailable).
- **`red-team-branch`: credential-free baseline now runs on every assessment**,
  regardless of findings. `rtk headers`, `cors`, `discover`, and `params` are
  framed as recon hygiene that fires even on a "clean" branch, not as proofs gated
  on a confirmed finding.
- **`red-team-branch`: the dynamic-proof ledger gate now checks the proof
  mechanism.** Each PROVEN/held row records the exact `rtk` subcommand used; a
  hand-rolled `curl` proof for a class that has an `rtk` subcommand does not pass
  the gate. `curl`/breakpoint is legitimate only for an uncovered class, a
  destructive sink, or a missing toolchain — and the row must name which.

## [0.1.2] - 2026-06-18

### Added

- **`contract-branch` skill** with the bundled `ctk` Rust tool: deterministic,
  formatter-proof breaking-change review of a branch's diff. Built on
  **tree-sitter** — one uniform parse mechanism with per-language contract rules
  as data. Extracts the full public contract surface (functions, methods, types,
  struct/Go fields, enum variants, constants, and aliases, with normalized
  signatures and visibility) at the base and the branch head across **Rust,
  TypeScript/JavaScript, Python, and Go**, diffs them, and emits reason-coded
  candidates — `REMOVED`, `REMOVED_DEPRECATED`, `SIGNATURE_CHANGED`,
  `VISIBILITY_REDUCED`, `ADDED` — each proved by a `before → after` signature at
  `file:line`, with an overall semver impact. Removal of an already-deprecated
  symbol is surfaced distinctly and ranked lower.
- **CI gate for `ctk assess`:** report-only by default; `--fail-on major|minor|any`
  exits non-zero as a merge gate, and `--baseline <file>` excludes accepted breaks
  from the gate while keeping them in the report.
- Reformatting, reordering members, and body rewrites never flag — only real
  token changes surface; unsupported languages and syntax errors are reported
  honestly rather than as a clean contract.

### Changed

- **`red-team-branch`: dynamic proof is now enforced, not optional.** Phase 3
  read-only proofs (`sweep --compare`, `matrix` GETs, `headers`, `cors`,
  `gql --introspection`, `timing`, `discover`) run automatically against a
  confirmed-local instance with no confirmation prompt; only mutating or
  destructive proofs (and any non-local target) still confirm first. A mandatory
  pre-verdict **dynamic proof ledger** blocks the verdict while any CONFIRMED
  critical/high finding or kill chain is still `NEEDS-DYNAMIC` without a named
  blocker, so the skill proves exploitation by default instead of on request. The
  report template gains the ledger section.

## [0.1.1] - 2026-06-18

### Added

- **Self-hosted marketplace** (`.claude-plugin/marketplace.json`): krafter now
  serves as its own marketplace, so it installs through the standard flow
  (`/plugin marketplace add iaserrat/krafter` → `/plugin install krafter@krafter`)
  and updates via `/plugin update krafter` — no manual workarounds needed.
- README install instructions and updated layout diagram.

## [0.1.0] - 2026-06-18

First public release.

### Added

- **`quality-branch` skill** with the bundled `cqt` Rust tool: deterministic
  code-quality review of a branch's diff. Measures per-function complexity
  deltas, repo-relative percentiles, churn × complexity hotspots,
  branch-introduced duplication, and dropped co-change coupling, then ranks the
  findings. Every finding cites a measurement at `file:line`.
- **`red-team-branch` skill** with the bundled `rtk` Rust tool: offensive,
  exploit-first security review of a branch's diff. Models the attacker's
  black-box view, confirms exploitability against the source, chains findings
  into kill chains, and proves them against a local instance. Local-only by
  default.
- Plugin manifest, README, and MIT license.
