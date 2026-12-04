---
name: check
description: "One pre-merge verdict for a change, branch or PR. Runs all three krafter measurements at once (complexity regressions, breaking public-API changes, new attack surface), verifies the candidates in parallel, and answers merge, merge with follow-ups, or fix first, with each reason backed by a measurement at file:line. Points to the full quality, contract or red-team review where a signal needs depth. It reports and does not edit code. Use when the user asks whether a change, branch or PR is ready to merge, ship or release; asks to check their changes before committing, pushing or opening a PR; asks for a pre-merge, pre-push or final check; or asks what is wrong with their branch without naming quality, API compatibility or security. Also use when a krafter commit or push hook reports problems and the user wants the full picture."
allowed-tools: Bash(krafter *) Bash(git *)
---

# Check

!`krafter scope check $ARGUMENTS || true`

## Rules

1. **No measurement, no finding.** Every reason in the verdict cites a `krafter` number, signature change or triaged route at `file:line`.
2. **Verify before reporting.** Quality and contract candidates go through their verifier agents; only confirmed ones count.
3. **Attack surface is a pointer, not a finding.** `check` does not attack; new surface leads to a recommendation to run `krafter:red-team`.
4. **One verdict, at most five reasons.** No report file unless the user asks.

## 1. Measure

The block above comes from `krafter scope`. If it says the binary is not built, run `krafter --version` with a 10-minute timeout, then `krafter scope check`.

If the block above shows the command instead of its output (Codex and pi do not run it), run `krafter scope check` yourself, with the user's base ref or `pr:<number>` as its argument. Where `krafter` is not on `PATH`, call `~/.krafter/bin/krafter`.

```bash
krafter check --scope <scope>
```

It returns three sections, each with a `gate` (`pass`, `warn`, `fail`) and its candidates, all with stable `id`s and `accepted` flags:

- `quality`: the top `assess` candidates, `dup` clones and `coupling` misses.
- `contract`: `semver_impact`, `version_check` and the breaking candidates.
- `surface`: changed entry points, trust boundaries and sinks from `krafter red-team triage`, with the lowest actor that reaches each.

## 2. Verify, in parallel

In one message, spawn:

- one `krafter:quality-verifier` per quality candidate with `gate` `warn` or `fail`, up to five;
- one `krafter:contract-verifier` per breaking contract candidate, up to five, with the package kind from the scope as "what is public here".

Skip candidates with `accepted: true`.

## 3. Verdict

Answer in this shape:

```
Verdict: merge | merge with follow-ups | fix first

Fix first
- <path:line> <what> — <measurement> — <fix>
Follow-ups
- ...
Security
- <n> new entry points reachable by <lowest actor>: <list>. Run /krafter:red-team before merging.
Not measured
- <unmeasured files>
```

- **Fix first**: a confirmed break of a public symbol without the matching version bump, a confirmed regression above p95 in a hotspot, or a missed co-change the verifier confirmed.
- **Merge with follow-ups**: confirmed findings that cost less, or new attack surface that has not been red-teamed.
- **Merge**: nothing confirmed and no new surface reachable below admin.

Offer the full review for the section that needs depth: `/krafter:quality`, `/krafter:contract`, or `/krafter:red-team`. For a finding the user decides to keep, run `krafter accept <id> --reason '<why>'`.
