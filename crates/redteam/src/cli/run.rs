//! Config and scope resolution, then one probe.

use super::Cli;
use super::commands::Cmd;
use crate::cmd;
use crate::config::Config;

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
