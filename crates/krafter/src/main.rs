//! krafter — one binary for the krafter skills, one command group per skill.
//! stdout = one JSON document, stderr = progress.
use clap::{Parser, Subcommand};

mod accept;
mod check;
mod diff;
mod hook;
mod json;
mod report;
mod scope;

#[derive(Parser)]
#[command(
    name = "krafter",
    // The plugin version bin/krafter builds from; "dev" for a plain cargo build.
    version = option_env!("KRAFTER_VERSION").unwrap_or("dev"),
    about = "Deterministic toolkits for the krafter skills"
)]
struct Cli {
    #[command(subcommand)]
    group: Group,
}

// Parsed once per process, so the variant size difference costs nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
enum Group {
    /// Code-quality metrics for the quality skill.
    Quality(quality::Cli),
    /// Breaking-change detection for the contract skill.
    Contract(contract::Cli),
    /// Offensive probes for the red-team skill (local-only).
    RedTeam(redteam::Cli),
    /// What the change is and what each group can measure in it.
    Scope(scope::Args),
    /// The scope's unified diff, for probes written as greps over a patch.
    Diff(diff::Args),
    /// Quality, contract and attack surface in one call, with a gate.
    Check(check::Args),
    /// Record a finding as intended, or list the recorded ones.
    Accept(accept::Args),
    /// Where a skill writes its report, and the HTML a person reads.
    Report(report::Args),
    /// Hook entry points called by hooks/hooks.json.
    Hook(hook::Args),
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().group {
        Group::Quality(c) => quality::run(c),
        Group::Contract(c) => contract::run(c),
        Group::RedTeam(c) => redteam::run(c),
        Group::Scope(a) => scope::run(a),
        Group::Diff(a) => diff::run(a),
        Group::Check(a) => {
            let ctx = repo::Flags {
                repo: None,
                base: None,
                scope: None,
            }
            .resolve()?;
            check::run(a, &ctx)
        }
        Group::Accept(a) => accept::run(a),
        Group::Report(a) => report::run(a),
        Group::Hook(a) => hook::run(a),
    }
}
