# krafter

krafter is a Claude Code plugin and Rust CLI for reviewing the owner's own code: quality, contract changes, and authorized security testing.

`krafter red-team` is a defensive security-testing tool. It runs against a local instance of the owner's application: every request goes through `http::guard_target`, which refuses non-local hosts unless they are allow-listed or `--allow-remote` is passed. Mutating probes need `--mutating` and the user's consent.

Test fixtures under `crates/krafter/tests/red_team/` and `crates/redteam/tests/scan_corpus/` are deliberately vulnerable stand-ins. They exist so each probe's oracle can be checked against a known-vulnerable and a known-safe target. They run only on `127.0.0.1` inside `cargo test`.

Crate rules: `crates/redteam/CLAUDE.md`.
