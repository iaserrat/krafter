//! The command line: global target flags, one subcommand per probe, and the
//! dispatch that resolves config and scope before running it.

use crate::cmd;
use crate::config::Config;
use clap::Subcommand;
use std::path::PathBuf;

// One variant per probe, in the order the skill lists them.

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

// The group's global flags: target, scope, safety switches, identity.

/// The `krafter red-team` group: target flags plus one command.
#[derive(clap::Args)]
pub struct Cli {
    /// Config file (default: ./redteam.toml, then $KRAFTER_HOME/redteam.toml).
    #[arg(long, global = true)]
    pub(crate) config: Option<PathBuf>,

    /// Repo root (default: git toplevel of the current directory).
    #[arg(long, global = true)]
    pub(crate) repo: Option<PathBuf>,

    /// Base ref the change is measured against (default: origin/HEAD or main).
    #[arg(long, global = true)]
    pub(crate) base: Option<String>,

    /// What to measure: worktree (default), staged, branch, session,
    /// commit:<rev>, range:<a>..<b>, paths:<glob>, pr:<n>.
    #[arg(long, global = true)]
    pub(crate) scope: Option<String>,

    /// Probe a host that is not loopback. Off by default: every probe refuses
    /// a non-local target unless this is passed and the user agreed.
    #[arg(long, global = true)]
    pub(crate) allow_remote: bool,

    /// Permit probes that change target state (bopla, race, fuzz --mutate,
    /// smuggle, matrix with a state-changing verb). Needs the user's agreement.
    #[arg(long, global = true)]
    pub(crate) mutating: bool,

    /// Print the requests a probe would send, without sending them.
    #[arg(long, global = true)]
    pub(crate) dry_run: bool,

    /// Ledger finding id this probe's result belongs to.
    #[arg(long, global = true, value_name = "ID")]
    pub(crate) finding: Option<String>,

    /// Target origin every probe's `--url` resolves against, e.g.
    /// http://localhost:3000.
    #[arg(long, global = true)]
    pub(crate) base_url: Option<String>,

    /// Header sent with every request, e.g. `--auth 'Authorization: Bearer …'`.
    /// Repeat for several headers.
    #[arg(long, global = true, value_name = "Header: value")]
    pub(crate) auth: Vec<String>,

    /// Named identity, used by cross-user probes (`--profile b`). From
    /// redteam.toml or `identities --login`; `anon` sends no headers.
    #[arg(long, global = true, value_name = "name: Header: value")]
    pub(crate) profile: Vec<String>,

    #[command(subcommand)]
    pub(crate) cmd: Cmd,
}

// Config and scope resolution, then one probe.

/// Load config, apply flag overrides, and run the command on a multi-thread
/// tokio runtime (what `#[tokio::main]` builds); prints one JSON document.
pub fn run(cli: Cli) -> anyhow::Result<()> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(dispatch(cli))
}

async fn dispatch(cli: Cli) -> anyhow::Result<()> {
    let cfg = Config::load(cli.config.as_deref())?;
    let repo_ctx = repo::Flags {
        repo: cli.repo,
        base: cli.base,
        scope: cli.scope,
    }
    .resolve()?;
    let mut ctx = cfg.into_ctx(cli.allow_remote);
    ctx.apply_overrides(cli.base_url, &cli.auth, &cli.profile)?;
    ctx.mutating = cli.mutating;
    ctx.dry_run = cli.dry_run;
    ctx.finding = cli.finding;
    cmd::set_finding(ctx.finding.clone());

    match cli.cmd {
        Cmd::Recon(a) => cmd::recon::run(a, &ctx).await,
        Cmd::Callback(a) => cmd::callback::run(a).await,
        Cmd::Sweep(a) => cmd::sweep::run(a, &ctx).await,
        Cmd::Bopla(a) => cmd::bopla::run(a, &ctx).await,
        Cmd::Matrix(a) => cmd::matrix::run(a, &ctx).await,
        Cmd::Discover(a) => cmd::discover::run(a, &ctx).await,
        Cmd::Params(a) => cmd::params::run(a, &ctx).await,
        Cmd::Fuzz(a) => cmd::fuzz::run(a, &ctx).await,
        Cmd::Race(a) => cmd::race::run(a, &ctx).await,
        Cmd::Timing(a) => cmd::timing::run(a, &ctx).await,
        Cmd::Sign(a) => cmd::sign::run(a),
        Cmd::Smuggle(a) => cmd::smuggle::run(a, &ctx).await,
        Cmd::Jwt(a) => cmd::jwt::run(a, &ctx).await,
        Cmd::Cors(a) => cmd::cors::run(a, &ctx).await,
        Cmd::Gql(a) => cmd::gql::run(a, &ctx).await,
        Cmd::Headers(a) => cmd::headers::run(a, &ctx).await,
        Cmd::Redirect(a) => cmd::redirect::run(a, &ctx).await,
        Cmd::Traverse(a) => cmd::traverse::run(a, &ctx).await,
        Cmd::Ssti(a) => cmd::ssti::run(a, &ctx).await,
        Cmd::Hostheader(a) => cmd::hostheader::run(a, &ctx).await,
        Cmd::Scan(a) => cmd::scan::run(a, &repo_ctx),
        Cmd::Triage(a) => cmd::triage::run(a, &repo_ctx),
        Cmd::Plan(a) => cmd::plan::run(a, &repo_ctx, &ctx),
        Cmd::Ledger(a) => cmd::ledger::run(a),
        Cmd::Identities(a) => cmd::identities::run(a, &ctx, &repo_ctx).await,
        Cmd::Up(a) => cmd::up::run(a, ctx.mutating),
        Cmd::Observe(a) => cmd::observe::run(a),
        Cmd::Trace(a) => cmd::trace::run(a),
    }
}
