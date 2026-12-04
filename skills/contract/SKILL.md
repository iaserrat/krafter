---
name: contract
description: "Diffs the public contract of a change against its base with the bundled krafter CLI: public functions, methods, types, fields, variants, constants, re-exports and wire schemas in Rust, TypeScript/JavaScript, Python and Go. Classifies each change (removed, renamed, parameter added, type narrowed, visibility reduced, added), finds the real callers, and makes one semver call checked against the version bump. Every finding cites a before → after signature at file:line; it reports and does not edit code. Use when the user asks whether a change, branch or PR breaks the public API, callers or downstream users; is backward compatible; needs a major, minor or patch bump; removed, renamed or changed exported functions, types, fields, endpoints or schema; or asks what semver version to release. Also use before cutting a release, when a krafter hook reports a breaking change, or when setting up a breaking-change CI gate. For a combined pre-merge verdict use krafter:check."
allowed-tools: Bash(krafter *) Bash(git *)
---

# Contract

!`krafter scope contract $ARGUMENTS || true`

## Rules

1. **No measurement, no finding.** A finding cites a `krafter contract` candidate: reason code, `before → after` signature, `file:line`. Anything else goes under "Consider".
2. **Codes, not verdicts.** The tool proves the signature moved; a `krafter:contract-verifier` agent decides whether a real caller breaks.
3. **Never call unmeasured files clean.** List every file in `unmeasured` as needing manual review.
4. **Lead with the breaking set.** `ADDED` surface is context, not a problem.
5. **One semver call**, compared with the version the branch declares.
6. **Assess; do not edit application code.**

| Thought | Reality |
|---|---|
| "It's only a parameter rename." | Python keyword callers break. Let the verifier decide. |
| "`pub` means public." | A `pub` item in a private module, or a symbol outside the package entry point, is not. `public: false` in the candidate says so. |
| "No candidates, so no break." | Check `unmeasured` and the wire schemas first. |

## Checklist

```
- [ ] 1. Scope and "what is public here" settled
- [ ] 2. assess run
- [ ] 3. Breaking candidates verified in parallel
- [ ] 4. Semver call and report
```

## 1. Scope

The block above comes from `krafter scope`. It names the package kind (`library`, `service`, `application`), the package entry points, the declared version at base and head, and which changed files `krafter contract` can read. If it says the binary is not built, run `krafter --version` with a 10-minute timeout and then `krafter scope contract`.

If the block above shows the command instead of its output (Codex and pi do not run it), run `krafter scope contract` yourself, with the user's base ref or `pr:<number>` as its argument. Where `krafter` is not on `PATH`, call `~/.krafter/bin/krafter`.

State in one line what counts as public here: every exported symbol of a published library, only the wire API of a service, or nothing binding in an application. This frames every severity.

## 2. Measure

```bash
krafter contract --scope <scope> assess
```

- `semver_impact`: the tool's call (`major`, `minor`, `patch`, `none`).
- `version_check`: the bump the branch declares against the bump it needs; `INSUFFICIENT` is a finding.
- `candidates`: `path`, `symbol`, `kind`, `line`, `reason`, `detail`, `public`, `before`, `after`, `semver`, `callers`, `id`. Reasons are in `references/break-catalog.md`:
  `REMOVED`, `REMOVED_DEPRECATED`, `RENAMED`, `SIGNATURE_CHANGED` (with `detail` such as `PARAM_ADDED_REQUIRED`, `PARAM_RENAMED`, `TYPE_NARROWED`, `RETURN_CHANGED`, `FIELD_ADDED_EXHAUSTIVE`, `VARIANT_ADDED_EXHAUSTIVE`), `VISIBILITY_REDUCED`, `SCHEMA_CHANGED` (OpenAPI, GraphQL, protobuf), `ADDED`.
- `unmeasured`: changed files with no contract rule.

Use `krafter contract surface --paths <file> [--rev <ref>]` to see a whole surface at either side, and `krafter contract callers --symbol <symbol>` for every call site.

## 3. Verify

Spawn one `krafter:contract-verifier` agent per candidate with `breaking: true`, in parallel. Pass the candidate JSON and the "what is public here" line. Keep BREAKING verdicts as findings; list COMPATIBLE and NOT-PUBLIC ones with their reason under "Measured but held".

## 4. Semver call and report

Start from `semver_impact`. Downgrade only with a verifier verdict per candidate ("the only `REMOVED` is NOT-PUBLIC"). Any BREAKING verdict on a public symbol is a major (a minor while the version is `0.x`).

Run `krafter report path contract` and write the Markdown there, following `references/report-template.md`. Lead with the semver call and the version check. Each finding has the signature diff, the verifier's verdict and callers, the migration, and `MEASURED` or `CONSIDER`.

End with the migration punch list: what breaks callers, what is additive, what is unmeasured. If nothing breaks, say "no breaking changes, no major bump needed" and stop.

Then run `krafter report render <path>` and, when `${user_config.open_report}` is true, add `--open`. Accept an intended break with `krafter accept <id> --reason '<why>'`.

For a CI gate: `krafter contract --scope range:<base>..HEAD assess --fail-on major` exits 2 on an unaccepted break.
