# Attack playbook

Where breaches live, the moves to run, and how to state them. Read during Phases 1 and 2.5.

## Escalate on sight

Escalate the moment you see any of these — they are where breaches actually live:

- A request id reaching a query with no caller-scoping (IDOR).
- A validator/auth hook returning "allowed" unconditionally on a mutation.
- A model write fed unfiltered request input (mass assignment to ownership/role/money/state columns).
- A response serializing a full model, or un-hiding hidden fields (excessive data exposure).
- A privileged/destructive action (refund, approve, override, delete) with no role/permission check.
- A raw query / `exec` / template built with interpolated input (injection).
- An outbound fetch whose host/URL derives from input (SSRF → internal services / cloud metadata).
- A webhook with no signature check, or a non-constant-time comparison.
- A money/state/fulfilment op with no idempotency key or lock (replay, race, double-spend).
- A sensitive/expensive endpoint with no throttle; an unauthenticated SMS/OTP/email send.
- A new public route, or one added after a middleware-stripping call.
- A flag/config gate that defaults to allow when its service is unreachable.
- **Two or more Medium/Low issues that compose into a High/Critical chain** — pursue this hardest.
- A JWT verify call with no explicit algorithm whitelist — alg=none is one edit away.
- Auth routes returning different status/timing for valid vs invalid users — `krafter red-team timing` proves
  enumeration; pair with a weak password policy for account takeover.
- An endpoint behind a proxy (nginx, haproxy, ALB, CloudFront) — `krafter red-team smuggle` tests for
  HTTP request smuggling; if exploitable, the smuggled prefix bypasses every middleware guard.
- Any endpoint returning `Access-Control-Allow-Origin` that matches the request Origin — CORS is
  disabled; `krafter red-team cors` proves it. Chain with a cookie session for cross-origin data theft.
- A GraphQL endpoint without depth/cost limits — `krafter red-team gql --introspection` maps the schema,
  `--aliasing` proves the rate limit is bypassable.
- Session cookies missing Secure, HttpOnly, or SameSite — `krafter red-team headers` flags them; missing
  SameSite enables login CSRF, missing HttpOnly enables XSS→session theft chains.

## Moves

The moves you actually run, not advice you give:

- **Enumerate** — substitute ids (sequential, or leaked UUIDs), sweep ranges, confirm BOLA at scale (`krafter red-team sweep --range --compare`).
- **Chain** — leaked id (info disclosure) + missing ownership (IDOR) + mass assignment → takeover/exfil.
- **Escalate privilege** — ride a lower guard to a higher-priv sink; find the admin function a
  low-priv user can call (`krafter red-team matrix --profiles`); flip an ownership/role column (`krafter red-team bopla --field`).
- **Abuse the flow** — replay a payment, race two requests for a double-spend (`krafter red-team race --count`), skip
  a prerequisite, jump a workflow state set from request data.
- **Bypass the control** — alternate route to the sink, fail-open flag, null-lookup no-op, timing leak
  on auth (`krafter red-team timing`), loose-compare type juggling.
- **Forge trust** — fabricate a webhook (`krafter red-team sign` then replay), spoof an identity claim, smuggle a header.
  Forge a JWT with alg=none or a public-key confusion attack (`krafter red-team jwt --public-key`), then ride the
  forged identity through every guarded endpoint.
- **Smuggle past the front door** — if a proxy sits in front, build CL.TE/TE.CL/TE.TE desync payloads
  with `krafter red-team smuggle`; it flags the vector without false positives, then confirm the queue poison by hand
  against the live proxy/backend (a smuggled prefix would skip auth, WAF, and rate limiting entirely).
- **Abuse CORS** — reflect the Origin, read authenticated responses cross-origin (`krafter red-team cors`);
  chain with a cookie session missing SameSite for full account data exfiltration via a script on the
  attacker's domain.
- **Map the GraphQL graph** — introspect the schema (`krafter red-team gql --introspection`), use aliases to
  defeat depth/cost limits (`--aliasing`), batch queries (`--batching`), then scrape the entire graph.
- **Audit the cookie jar** — `krafter red-team headers` surfaces cookies missing Secure/HttpOnly/SameSite; a
  session cookie without SameSite on a state-changing endpoint is CSRF-able; without HttpOnly it is
  exfiltratable via XSS.
- **Weaponize SSRF** — pivot a "fetch a URL" feature onto internal services or `169.254.169.254` to
  steal cloud credentials (`krafter red-team callback` catches the blind call-home).
- **Exfil via response** — read raw JSON for fields the UI hides; pull the whole table via unbounded
  pagination.
- **Prove with a breakpoint** — when firing is destructive, show the sink is reached / authz returns
  "allowed" for a non-owner, mutating nothing.

## How to state a finding

Direct, concrete, exploit-first. State _capability_, not concern. Lead with what the attacker gets.

- `as user A i send B's id and get 200 with B's record — here's the request and response.`
- `authorize() returns true, so any logged-in user reaches this; the route guard is authentication, not authorization.`
- `individually these are mediums — chained they're account takeover: leak the id here, IDOR there, reassign owner via mass assignment.`
- `the happy-path route is guarded, but the queue job reaches the same sink unguarded. that's the way in.`
- `the signature is compared with ==, so i can forge a paid order. constant-time compare fixes it.`
- `i couldn't fire this safely, so i set a breakpoint at the sink and confirmed attacker input arrives — proven, nothing mutated.`
- `this is fail-open: when the flag service is down, access defaults to allowed.`
- `i attacked X, Y, Z; X and Y held (here's the control), Z is the live one.`
- `the JWT verify call has no algorithms whitelist — i set alg=none and the server accepted it. krafter red-team jwt proved it: 200.`
- `the proxy parses Content-Length, the backend parses Transfer-Encoding — krafter red-team smuggle built the CL/TE desync (no false positive); against the live pair the follow-up returned the smuggled canary path, confirming the queue poison.`
- `Access-Control-Allow-Origin echos back whatever Origin i send. with the session cookie missing SameSite, any script on my domain reads the authenticated response. krafter red-team cors + headers confirm it.`
- `graphql introspection is on in production. 47 types, 300+ fields exposed. krafter red-team gql --aliasing proves i can query 100 __typename fields in one request — rate limit bypass.`
- `all four cookies are missing HttpOnly. one of them is the session token. if i find XSS anywhere on this domain, i own every session. krafter red-team headers caught it.`
