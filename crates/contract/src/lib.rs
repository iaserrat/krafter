//! `krafter contract` — deterministic measurement driven by the
//! `contract-branch` skill: it extracts a public API surface and diffs it
//! across refs into reason-coded breaking-change candidates; the skill judges.
//!
//! Design contract (so an agent can drive it):
//!   - stdout = a single JSON document with the result (parse this)
//!   - stderr = human-readable progress / warnings
//!   - deterministic: every signal is a function of repo state, no wall-clock
pub mod cmd;
pub mod pkg;
pub mod reach;
mod surface;

use clap::Subcommand;

/// The `krafter contract` group: `--repo` / `--base` plus one command.
#[derive(clap::Args)]
pub struct Cli {
    #[command(flatten)]
    flags: repo::Flags,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// The spine: ranked, reason-coded breaking-change candidates vs base.
    Assess(cmd::assess::Args),
    /// The public contract surface of given files (no git).
    Surface(cmd::surface::Args),
    /// Every call site of a symbol, through imports where the language allows.
    Callers(cmd::callers::Args),
}

/// Resolve repo + base and run the command; prints one JSON document.
pub fn run(cli: Cli) -> anyhow::Result<()> {
    let ctx = cli.flags.resolve()?;
    match cli.cmd {
        Cmd::Assess(a) => cmd::assess::run(a, &ctx),
        Cmd::Surface(a) => cmd::surface::run(a, &ctx),
        Cmd::Callers(a) => cmd::callers::run(a, &ctx),
    }
}

/// Candidates for one file, both sides read from the scope: the unit the
/// `post-edit` hook measures.
pub fn file_candidates(
    ctx: &repo::Ctx,
    path: &str,
) -> anyhow::Result<Vec<cmd::assess::model::Candidate>> {
    let before_side = ctx.scope.before_side(&ctx.repo, &ctx.base)?;
    let after_side = ctx.scope.after_side();
    let before = cmd::surface_on(&before_side, &ctx.repo, path);
    let after = cmd::surface_on(&after_side, &ctx.repo, path);
    let mut candidates =
        cmd::assess::classify::compare(&before.symbols, &after.symbols, path, &after.lang);
    cmd::assess::gate::apply_accepted(&mut candidates, &repo::accepted::ids(&ctx.repo));
    Ok(candidates)
}

/// The package kind, its versions on both sides, and whether the declared bump
/// covers `required` (`major`, `minor`, `none`). Read from the manifests only.
pub fn version_check(ctx: &repo::Ctx, required: &str) -> serde_json::Value {
    let manifest = manifest_name(&ctx.repo);
    let tool = pkg::tool_for(&manifest);
    let base_version = repo::blob_at(&ctx.repo, &ctx.base, &manifest)
        .and_then(repo::source::guard_bytes)
        .and_then(|bytes| pkg::version_in(&String::from_utf8_lossy(&bytes), tool));
    let package = pkg::package(&ctx.repo, base_version);
    pkg::version_check(&package, required)
}

/// The manifest the package facts come from, in detection order.
fn manifest_name(repo: &std::path::Path) -> String {
    for name in ["Cargo.toml", "package.json", "pyproject.toml", "go.mod"] {
        if repo.join(name).exists() {
            return name.to_string();
        }
    }
    "Cargo.toml".to_string()
}

/// Whether the contract extractor has a rule table for this path.
pub fn measures(path: &str) -> bool {
    matches!(
        path.rsplit('.').next().unwrap_or_default(),
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "py" | "go"
    )
}
