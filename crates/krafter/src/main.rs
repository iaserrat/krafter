//! krafter — one binary for the krafter skills, one command group per skill.
//! stdout = one JSON document, stderr = progress.
use clap::{Parser, Subcommand};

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
    /// Code-quality metrics for the quality-branch skill.
    Quality(quality::Cli),
    /// Breaking-change detection for the contract-branch skill.
    Contract(contract::Cli),
    /// Offensive probes for the red-team-branch skill (local-only).
    RedTeam(redteam::Cli),
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().group {
        Group::Quality(c) => quality::run(c),
        Group::Contract(c) => contract::run(c),
        Group::RedTeam(c) => redteam::run(c),
    }
}
