//! The proof ledger. A probe record and a finding row are the same row keyed by
//! finding id: probes append evidence, `add` classifies, `block` records a
//! legitimate stop, `check` is the gate the skill must pass.

mod check;
mod record;
pub(crate) mod row;
mod store;

pub use record::record_probe;
pub(crate) use record::statuses;

use crate::cmd;

use clap::Subcommand;
use std::path::PathBuf;

/// `krafter red-team ledger` — record and gate attack evidence.
#[derive(clap::Args)]
pub struct Args {
    /// Markdown table instead of JSON.
    #[arg(long, global = true)]
    format: Option<String>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add or reclassify a finding from the white-box phase.
    Add(AddArgs),
    /// Mark a finding BLOCKED with one of the allowed reasons.
    Block(BlockArgs),
    /// Exit 2 while a critical/high finding is unproven or proven by the wrong probe.
    Check,
}

#[derive(clap::Args)]
struct AddArgs {
    id: String,
    #[arg(long)]
    class: String,
    #[arg(long)]
    severity: String,
    #[arg(long)]
    status: Option<String>,
}

#[derive(clap::Args)]
struct BlockArgs {
    id: String,
    #[arg(long)]
    reason: String,
}

pub fn run(args: Args) -> anyhow::Result<()> {
    let path = store::path()?;
    let mut ledger = store::load(&path)?;
    match args.cmd {
        Cmd::Add(a) => {
            row::validate(
                &a.class,
                &a.severity,
                a.status.as_deref().unwrap_or(row::NEEDS_DYNAMIC),
            )?;
            let row = ledger.upsert(&a.id);
            row::classify(row, a.class, a.severity, a.status);
            store::save(&path, &ledger)?;
            cmd::emit(&ledger.document(PathBuf::from(".krafter").to_string_lossy().as_ref()));
        }
        Cmd::Block(a) => {
            row::allowed_reason(&a.reason)?;
            let row = ledger.upsert(&a.id);
            row.status = row::BLOCKED.to_string();
            row.excerpt = a.reason;
            store::save(&path, &ledger)?;
            cmd::emit(&ledger.document(".krafter"));
        }
        Cmd::Check => {
            let verdict = check::evaluate(&ledger);
            if args.format.as_deref() == Some("md") {
                println!("{}", check::markdown(&ledger));
            } else {
                cmd::emit(&verdict.document(&ledger));
            }
            if !verdict.ok {
                std::process::exit(2);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
