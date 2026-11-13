# red-team-branch

An **offensive** security skill for Claude Code: treat a git branch's diff as hostile, model the
attacker's view, chain findings into a kill chain to the crown jewels, and prove the worst against a
**local** instance. Repo-, stack-, and domain-agnostic — it learns the target at runtime and adapts.

It produces a severity-ranked, exploit-first findings report with kill chains, recommendations, and
education. It assesses; it does not fix.

## Layout

| Path | What it is |
|---|---|
| `SKILL.md` | the methodology Claude follows (recon → black box → white box → chain → dynamic → report) |
| `references/pitfall-catalog.md` | stack-adaptable vulnerability-class catalog (OWASP API/Web + framework traps) |
| `redteam.example.toml` | starting config for `krafter red-team` |
| `references/report-template.md` | report skeleton, severity rubric, kill-chain + finding templates |
| `../../crates/redteam/README.md` | `krafter red-team` command reference + worked examples |

## Setup

The skill itself needs no build: Claude reads `SKILL.md` and the references directly. The measuring
is done by `krafter red-team`, a subcommand group of the plugin's one `krafter` binary.

The plugin ships **no compiled binary**: `bin/krafter` builds it from this repo's source (which you can
audit) into `~/.krafter` the first time a skill runs it. That build needs the **Rust toolchain** (cargo +
rustc, via [rustup](https://rustup.rs)) and a C compiler for the tree-sitter grammars, and takes a few
minutes once.

### Configure

The skill copies `redteam.example.toml` to `~/.krafter/redteam.toml` (outside the repo, because it holds
auth headers). Edit it:
- `http.base_url` — where the target serves locally (discover it with `krafter red-team recon`).
- `[http.headers]` — the **low-privilege attacker's** credentials (e.g. `Authorization`/`Cookie`).
- `[profiles.b]` — a **second user's** credentials; the keystone for cross-user proof. `sweep --compare b`,
  `matrix --profiles b`, and `bopla --as b` need it to upgrade a "LIKELY IDOR" verdict to "PROVEN".
  Configure it now, not at Phase 3 (the built-in `anon` profile is the no-credentials control).
- `[safety]` — `krafter red-team` is **local-only by default**; non-local targets are refused unless
  allow-listed or `--allow-remote` is passed (only ever with explicit authorization).

> **Pass `--config ~/.krafter/redteam.toml`** (a group flag, after `red-team`). `krafter red-team` only
> auto-loads `./redteam.toml` from the current directory, so without the flag it silently uses an
> empty default config — no base_url, no auth, no profiles.

## Using the skill

Ask Claude to red-team a branch (e.g. *"red-team this branch"*, *"is this branch secure?"*, *"what
could an attacker do with these changes?"*). The skill will:

1. **Recon** the target — stack, auth model, crown jewels, the project's own security conventions, and
   the **live attack surface** (running servers, docker containers, exposed ports).
2. **Black box** — hypothesize attacks from the diff before reading the defenses.
3. **White box** — trace each tainted input from entry to sink; confirm or refute.
4. **Chain** — compose findings into kill chains to the crown jewels.
5. **Dynamic** — prove the survivors on the local instance, using `krafter red-team` for the tedious probes.
6. **Report** — exploit-first findings, kill chains, recommendations, education, closing with a clear,
   actionable fix plan (verdict + prioritized remediation punch list).

See `SKILL.md` for the full methodology and `../../crates/redteam/README.md` for the `krafter red-team` command reference.

## Safety & authorization

This is offensive tooling for **authorized** assessment of code you own or are engaged to test. The
dynamic phase and `krafter red-team` are local-only by default, use seeded/test accounts, avoid destructive
payloads, and clean up after themselves. The local-only guard is a guardrail, not a license — do not
point any of this at systems you are not authorized to test.
