# krafter red-team probes

Every probe prints JSON on stdout and progress on stderr, refuses non-local targets unless the host is allow-listed, and appends its result to the proof ledger (`krafter red-team ledger`). `krafter red-team <cmd> --help` is authoritative for flags.

## Contents

- Identities and configuration
- Probe → class table
- Read-only vs mutating
- Reading verdicts

## Identities and configuration

Pass what recon found as global flags; a config file is optional.

```bash
krafter red-team --base-url http://localhost:<port> \
    --auth 'Authorization: Bearer <actor A>' \
    --profile 'b: Authorization: Bearer <actor B>' \
    sweep --url '/api/records/{id}' --range 1-500 --compare b --finding H3
```

- `--auth` sets actor A only, so it never leaks into the built-in `anon` control. `--header` is sent by every identity.
- Take test users from the repo's seeders, fixtures and compose files. Without a second identity, cross-user probes can only reach `LIKELY`, not `PROVEN`.
- A config file is read only from `--config <path>`, `./redteam.toml` or `$KRAFTER_HOME/redteam.toml`. The example is `${CLAUDE_SKILL_DIR}/redteam.example.toml`; keep a copy outside the repo because it holds auth headers.
- `--finding <id>` links the result to a hypothesis or finding id in the ledger.

## Probe → class table

| Probe | Proves | Class |
|---|---|---|
| `recon [--docker]` | listening ports, HTTP fingerprints, containers | attack surface |
| `discover` | hidden or sensitive routes (admin, `.env`, `.git`, actuator), soft-404 filtered; paths with no response are listed in `unreached` and make it INCONCLUSIVE | misconfiguration (API8) |
| `params --url <path>` | undocumented parameters the server reacts to | hidden inputs |
| `headers --url <target>` | a cookie without Secure, HttpOnly or SameSite (PROVEN); missing HSTS, CSP, XFO or server disclosure alone is LIKELY | insecure cookie |
| `cors --url <endpoint> [--preflight]` | origin reflection, `null` origin, wildcard with credentials | misconfiguration, data exposure |
| `sweep --url <path with {id}> --range 1-500 --compare b` | actor A reads what B owns and `anon` cannot; harvests leaked field names | BOLA/IDOR (API1), data exposure (API3) |
| `bopla --url <write> --read-url <read> --field is_admin=true` | a privileged field accepted and persisted | mass assignment (API3) |
| `matrix --url <path> --methods GET,POST,DELETE --profiles b` | a verb a lesser actor can call | function-level authz (API5) |
| `callback --port 9099 [--canary rtk-canary]` | a blind SSRF or injection: PROVEN only when a captured request carries the canary in its path or query | SSRF (API7) |
| `fuzz --mutate --url '/s?q={FUZZ}' [--channel url\|body\|header\|multipart]` | coverage-guided mutation fuzzing, triaged and minimized anomalies | injection, logic |
| `race --url <path> --count 30` | TOCTOU or double-spend from simultaneous requests | business flow (API6) |
| `timing --a-value valid --b-value invalid` | account enumeration, non-constant-time compare | broken auth (API2) |
| `sign --secret <k> --format stripe` | a forged webhook signature (offline) | webhooks (API10) |
| `jwt --token <jwt> --verify-url <endpoint>` | `alg=none`, RS→HS confusion, blank secret, `kid` injection | broken auth (API2) |
| `gql --url <target> [--introspection] [--batching] [--aliasing]` | schema exposure, batching, alias rate-limit bypass | resource consumption (API4) |
| `smuggle --url http://host:port [--pipeline]` | CL.TE / TE.CL / TE.TE desync; `--pipeline` sends attack and follow-up on one connection to confirm a queue poison | request smuggling |
| `redirect --url '/go?next={FUZZ}'` | the target sends the client to an attacker host (protocol-relative and `@` forms included) | open redirect |
| `fuzz --url '/file?n={FUZZ}' --payloads traversal --match-substr root:` | a request reads a file the route never served, proven by file content | path traversal / LFI |
| `fuzz --url '/hello?name={FUZZ}' --payloads ssti --match-substr 4011` | the server evaluates `{{1337*3}}` to `4011`; an echo cannot | template injection |

## Plan: the work queue for an agent

`krafter red-team plan` runs `scan` and `triage`, reads the ledger, and prints every finding as an ordered step with the probe that can confirm it and the exact command. Placeholders it cannot know (`<ROUTE>`, `<PARAM>`, `<TOKEN>`, `<SECRET>`) are listed in `missing`; a step whose `missing` is empty is ready to run. `needs_mutating` steps also need `--mutating` and the user's yes.

```bash
krafter red-team plan --scope worktree --base-url "$BASE"
krafter red-team plan --scope worktree --brief      # at most ten lines
```

`review` lists the changed entry points and sinks with their `file:line`, so the static findings are not the only thing on the list.

## Static scan: code patterns with reachability

`krafter red-team scan --scope worktree` reads the change, not a URL. It matches sink patterns per language and reports a finding only when request input reaches the sink in the same function or a function enclosing it; a parameterised query, a `basename()` or a host allowlist between input and sink clears it. Each finding carries its CWE, its evidence, the forwarding chain it followed, and the probe above that can confirm it. Use it before Phase 1: it is a hypothesis generator with a `file:line`, not proof.

```bash
krafter red-team scan --scope worktree --min-severity high
```

## Read-only vs mutating

Read-only, run without asking against a confirmed-local target: `recon`, `discover`, `params`, `headers`, `cors`, `redirect`, `sweep`, `matrix` with GET/HEAD, `gql --introspection`, `timing`, `sign`, `jwt`.

Mutating, refused by the CLI unless `--mutating` is passed: `bopla`, `race`, `fuzz --mutate`, `smuggle`, `matrix` with POST/PUT/PATCH/DELETE. Ask the user before the first one, naming the exact command and the finding it proves. Seeded test accounts only.

## Reading verdicts

Every probe emits `status`, decided by its own oracle; the ledger reads that field and nothing else, and a missing or unknown one is `INCONCLUSIVE`.

| Status | Meaning | Closes a critical/high row |
|---|---|---|
| `PROVEN` | the oracle saw the exploit's effect | yes, by the class's probe |
| `COULD-NOT-REPRODUCE` | the target answered and the attack failed | yes, by the class's probe; say why in the report |
| `LIKELY` | a signal the probe cannot turn into proof | only where the class's ceiling is `LIKELY` (`discover`, `race`, `timing`) |
| `INCONCLUSIVE` | the target never answered usefully (down, errors, WAF) | no |

A class with no probe (`weak_tls`, `hardcoded_secret`, `host_header`, ...) closes only with `ledger block <id> --reason manual-only` after the manual step `plan` prints.

- Read the verdict, not the status counts. `INCONCLUSIVE` with `blocked_responses` means a WAF or rate limiter corrupted the run: lower `--concurrency` and rerun; it does not mean "no IDOR".
- A fail-open finding (access granted on an ownerless record) shows as `LIKELY`: actor A gets 200 while a legitimate non-owner gets 403 and `anon` 401. That contrast is the proof.
- A long fuzz campaign uses `--state campaign.json`; a short `--max-exec` that finds nothing proves nothing.
