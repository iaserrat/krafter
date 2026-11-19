//! `krafter red-team trace` — the static path from one handler input to the
//! sinks it reaches, across function calls in the repository. Partial by
//! construction: every edge it cannot resolve is listed, never guessed away.

mod classify;
mod index;
mod output;
mod parse;
mod record;
mod walk;

#[cfg(test)]
mod tests;

use crate::cmd;
use index::Index;
use parse::Entry;
use record::{Control, Hop, Sink, Tracer};
use serde_json::json;

/// Calls followed from the entry, so a cycle cannot loop forever.
const MAX_DEPTH: usize = 3;
const MAX_HOPS: usize = 60;
const BODY_LINES: usize = 400;

#[derive(clap::Args)]
pub struct Args {
    /// Handler to start from, as `path:line`.
    #[arg(long, value_name = "path:line")]
    pub entry: String,

    /// Input to follow. Omitted: every request-shaped name in the handler.
    #[arg(long)]
    pub param: Option<String>,

    /// Repository root (default: git toplevel of the current directory).
    #[arg(long)]
    pub repo: Option<std::path::PathBuf>,
}

pub fn run(a: Args) -> anyhow::Result<()> {
    let repo_ctx = repo::Flags {
        repo: a.repo.clone(),
        base: None,
        scope: None,
    }
    .resolve()?;
    let entry = Entry::parse(&a.entry)?;
    if !repo_ctx.repo.join(&entry.path).exists() {
        anyhow::bail!("--entry {}: no such file in the repository", a.entry);
    }
    let index = Index::build(&repo_ctx.repo)?;
    let mut tracer = Tracer::new(&repo_ctx.repo, &index);
    tracer.walk(&entry.path, entry.line, a.param.as_deref());
    cmd::emit(&json!({
        "tool": "trace",
        "schema": "krafter.red-team.trace/v1",
        "entry": a.entry,
        "param": a.param,
        "hops": tracer.hops.iter().map(Hop::json).collect::<Vec<_>>(),
        "sinks": tracer.sinks.iter().map(Sink::json).collect::<Vec<_>>(),
        "controls": tracer.controls.iter().map(Control::json).collect::<Vec<_>>(),
        "alternate_routes": [],
        "unresolved": tracer.unresolved.iter().cloned().collect::<Vec<_>>(),
        "partial": !tracer.unresolved.is_empty(),
        "note": "static path, not proof: hops are resolved by name across the repository, not through imports; a sink is reachable only if every hop holds at runtime",
    }));
    Ok(())
}
