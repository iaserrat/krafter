---
name: quality
description: "Measures what a change did to code complexity, duplication and co-change coupling with the bundled krafter CLI, ranks the outliers against the repository's own distribution, and verifies each one by reading the code. Works on uncommitted work, a branch, a commit range or a pull request. Every finding cites a measurement at file:line; it reports and does not edit code. Use when the user asks whether a change, branch or PR made the code worse, more complex or harder to maintain; what got more complex; where the risky or tangled code is; whether something was copy-pasted or duplicated; whether a file that usually changes with another was forgotten; or wants a quality gate or reproducible maintainability numbers for a diff. Also use when a krafter hook reports a complexity regression, duplication or a missed co-change. For interface or abstraction design questions use software-design instead; for a combined pre-merge verdict use krafter:check."
allowed-tools: Bash(krafter *) Bash(git *)
---

# Quality

!`krafter scope quality $ARGUMENTS || true`

## Rules

1. **No measurement, no finding.** A finding cites a `krafter quality` number at `file:line`: a before→after delta, a repo percentile, a hotspot score, a clone pair or a coupling miss. Anything else goes under "Consider".
2. **Rank by delta and the repo's own percentiles**, never by folklore thresholds such as "complexity over 10".
3. **Honour `parse_ok: false` and `unmeasured`.** Never report a number the tool flagged as unreliable, and never call unmeasured files clean.
4. **Verify before reporting.** A candidate is reported only after a `krafter:quality-verifier` agent CONFIRMS it.
5. **At most five findings**, heaviest first. Credit `IMPROVED` functions.
6. **Assess; do not edit application code.**

| Thought | Reality |
|---|---|
| "The number is high but the code reads fine." | Send it to the verifier; a REJECTED verdict with a reason is the output. |
| "I can see it's complex without measuring." | Without a number it is a "Consider", not a finding. |
| "Small branch, skip coupling." | `coupling` is the only signal for a forgotten edit; it is cheap. |

## Checklist

```
- [ ] 1. Scope read from the block above
- [ ] 2. assess, dup, coupling, lint run
- [ ] 3. Top candidates verified in parallel
- [ ] 4. Report written and rendered
```

## 1. Scope

The block above comes from `krafter scope`: repository, branch, base, scope mode, changed files, and which files `krafter quality` can measure. If it says the binary is not built, run `krafter --version` with a 10-minute timeout and then `krafter scope quality`.

If the block above shows the command instead of its output (Codex and pi do not run it), run `krafter scope quality` yourself, with the user's base ref or `pr:<number>` as its argument. Where `krafter` is not on `PATH`, call `~/.krafter/bin/krafter`.

If no changed file is measurable, say so and stop. Use the scope's `--scope` value in every command below.

## 2. Measure

```bash
krafter quality --scope <scope> assess --top 20     # ranked, reason-coded candidates
krafter quality --scope <scope> dup                 # clones the change introduced
krafter quality --scope <scope> coupling            # usual co-change partners the change skipped
krafter quality --scope <scope> lint                # the repo's own linters, limited to changed lines
```

`assess` reason codes, mapped to `references/smell-catalog.md`:

- `REGRESSION_ABOVE_P95`, `NEW_COMPLEXITY_HIGH`: a repo-relative outlier the change caused.
- `COMPLEXITY_IN_HOTSPOT`, `NEW_IN_HOTSPOT`: complexity added to frequently-changed code.
- `LARGE_ARG_LIST`, `MANY_EXIT_POINTS`: structure a single complexity number misses.
- `IMPROVED`: a cleanup; credit it.

Candidates marked `accepted: true` are in the repo's `.krafter/accepted` file; list them in one line and do not verify them. Drill down when needed with `delta`, `hotspot --top 20`, `calibrate` or `metrics --paths <file>`.

## 3. Verify

Spawn one `krafter:quality-verifier` agent per candidate, in parallel, for the ten highest-ranked `assess` candidates plus every `dup` clone and `coupling` miss. Pass the candidate JSON. Report only CONFIRMED verdicts; say how many candidates you did not verify.

Then read the changed code yourself for what a number cannot see: a wrapper that adds no meaning, a repeated conditional that wants a data type, a misleading name. File these under "Consider". For structural design problems, suggest the `software-design:review` skill.

## 4. Report

Run `krafter report path quality` for the report path and write the Markdown there, following `references/report-template.md`. Each finding has the measurement, the verifier's cost sentence, the fix at an existing pattern `path:line`, and `MEASURED` or `CONSIDER`.

End with the summary: merge readiness (merge / merge with follow-ups / fix first) in terms of the measured deltas, then the ordered actions. If nothing was confirmed, say "merge it" and stop.

Then run `krafter report render <path>` and, when `${user_config.open_report}` is true, add `--open`.

To accept a finding the user decides to keep, run `krafter accept <id> --reason '<why>'`; hooks and later runs stop reporting it.

## Calibrate to the ask

- Quick check: `assess` and `coupling`, verify the top five, a short report.
- Thorough or strict: everything above, `hotspot --top 20`, verify every candidate above p90.
