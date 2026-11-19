//! `krafter quality` — deterministic measurement driven by the
//! `quality-branch` skill: it computes numbers, the skill does the judging.
//!
//! Design contract (so an agent can drive it):
//!   - stdout = a single JSON document with the result (parse this)
//!   - stderr = human-readable progress / warnings
//!   - deterministic: every signal is a function of repo state, no wall-clock
pub mod calibration;
pub mod cmd;
mod engine;
mod git;
mod hooks;
mod util;

pub use hooks::{Regression, file_regressions};

use clap::Subcommand;

/// The `krafter quality` group: `--repo` / `--base` plus one command.
#[derive(clap::Args)]
pub struct Cli {
    #[command(flatten)]
    flags: repo::Flags,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Unified branch quality: ranked, reason-coded candidate findings.
    Assess(cmd::assess::Args),
    /// Per-function metrics for given files.
    Metrics(cmd::metrics::Args),
    /// Before/after complexity for functions the branch changed.
    Delta(cmd::delta::Args),
    /// Rank files by churn x complexity; flag branch-touched hotspots.
    Hotspot(cmd::hotspot::Args),
    /// The repo's own metric distribution (percentiles) for ranking.
    Calibrate(cmd::calibrate::Args),
    /// Detect duplication the branch introduces (cross-file clones).
    Dup(cmd::dup::Args),
    /// Temporal coupling: files that historically co-change but the branch missed.
    Coupling(cmd::coupling::Args),
    /// The languages each group measures, printed from the engines themselves.
    Languages(cmd::languages::Args),
    /// The repository's own linter, filtered to the lines this change touched.
    Lint(cmd::lint::Args),
}

/// Resolve repo + base and run the command; prints one JSON document.
pub fn run(cli: Cli) -> anyhow::Result<()> {
    let ctx = cli.flags.resolve()?;
    match cli.cmd {
        Cmd::Assess(a) => cmd::assess::run(a, &ctx),
        Cmd::Metrics(a) => cmd::metrics::run(a, &ctx),
        Cmd::Delta(a) => cmd::delta::run(a, &ctx),
        Cmd::Hotspot(a) => cmd::hotspot::run(a, &ctx),
        Cmd::Calibrate(a) => cmd::calibrate::run(a, &ctx),
        Cmd::Dup(a) => cmd::dup::run(a, &ctx),
        Cmd::Coupling(a) => cmd::coupling::run(a, &ctx),
        Cmd::Languages(a) => cmd::languages::run(a, &ctx),
        Cmd::Lint(_) => cmd::lint::run(&ctx),
    }
}

/// Whether the metrics engine parses this path at all. `krafter scope` reports
/// the answer instead of a documented list.
pub fn measures(path: &str) -> bool {
    rust_code_analysis::get_language_for_file(std::path::Path::new(path)).is_some()
}
