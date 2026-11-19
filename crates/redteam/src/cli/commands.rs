//! One variant per probe, in the order the skill lists them.

use crate::cmd;
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum Cmd {
    /// What is listening locally: ports, docker containers, HTTP servers.
    Recon(cmd::recon::Args),
    /// Stand up a listener and report whether the target can reach it: SSRF,
    /// blind XXE, out-of-band callbacks.
    Callback(cmd::callback::Args),
    /// Sequential id or object sweep, comparing one identity against another:
    /// IDOR, BOLA.
    Sweep(cmd::sweep::Args),
    /// Body-parameter over-posting: does a field the form never shows get
    /// accepted and change state?
    Bopla(cmd::bopla::Args),
    /// The same request repeated across methods and identities: broken
    /// function-level authorization.
    Matrix(cmd::matrix::Args),
    /// Hidden routes, files and debug endpoints.
    Discover(cmd::discover::Args),
    /// Query and body parameters the target accepts but the change never
    /// documents.
    Params(cmd::params::Args),
    /// Payload fuzzing with a differential oracle: injection classes.
    Fuzz(cmd::fuzz::Args),
    /// Concurrent identical requests: race conditions in state transitions.
    Race(cmd::race::Args),
    /// Two-request timing comparison: user enumeration and blind comparisons.
    Timing(cmd::timing::Args),
    /// Signature verification of webhooks, with and without a mutated payload.
    Sign(cmd::sign::Args),
    /// HTTP request smuggling: CL.TE, TE.CL, TE.TE via raw TCP.
    Smuggle(cmd::smuggle::Args),
    /// JWT attacks: alg=none, key confusion, blank secret, kid injection.
    Jwt(cmd::jwt::Args),
    /// CORS misconfig: origin reflection, null origin, wildcard+credentials.
    Cors(cmd::cors::Args),
    /// GraphQL probe: introspection, batching, alias bypass, GET queries.
    Gql(cmd::gql::Args),
    /// Response header audit: cookies, CSP, HSTS, XFO, Server disclosure.
    Headers(cmd::headers::Args),
    /// Open redirect: does the target send the client to an attacker host?
    Redirect(cmd::redirect::Args),
    /// Path traversal / LFI: does a request read a file the route never served?
    Traverse(cmd::traverse::Args),
    /// Template injection: does the server evaluate what it was given?
    Ssti(cmd::ssti::Args),
    /// Host header injection: is the attacker's host reflected?
    Hostheader(cmd::hostheader::Args),
    /// Code-level vulnerability patterns on the change, with reachability.
    Scan(cmd::scan::Args),
    /// The change's attack surface: routes, guards, sinks, unchanged facts.
    Triage(cmd::triage::Args),
    /// The work queue: findings to probes, with the command to run.
    Plan(cmd::plan::Args),
    /// Proof ledger: record findings, block legitimately, gate the report.
    Ledger(cmd::ledger::Args),
    /// Seeded test users, with the source line that proves each one.
    Identities(cmd::identities::Args),
    /// Boot the repository's docker-compose stack and report its base URL.
    Up(cmd::up::Args),
    /// Watch a log or container for the line a probe should have caused.
    Observe(cmd::observe::Args),
    /// Static path from one handler input to the sinks it reaches.
    Trace(cmd::trace::Args),
}
