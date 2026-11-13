//! `krafter contract` — deterministic measurement driven by the
//! `contract-branch` skill: it extracts a public API surface and diffs it
//! across refs into reason-coded breaking-change candidates; the skill judges.
//!
//! Design contract (so an agent can drive it):
//!   - stdout = a single JSON document with the result (parse this)
//!   - stderr = human-readable progress / warnings
//!   - deterministic: every signal is a function of repo state, no wall-clock
mod cmd;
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
}

/// Resolve repo + base and run the command; prints one JSON document.
pub fn run(cli: Cli) -> anyhow::Result<()> {
    let ctx = cli.flags.resolve()?;
    match cli.cmd {
        Cmd::Assess(a) => cmd::assess::run(a, &ctx),
        Cmd::Surface(a) => cmd::surface::run(a, &ctx),
    }
}
