//! `krafter red-team` — offensive Swiss-army knife for the
//! `red-team-branch` skill. Local-only by default.
//!
//! Contract: stdout=one JSON doc, stderr=progress, local-only guard, no redirects.
mod cli;
pub mod cmd;
mod config;
mod http;
mod util;

pub use cli::{Cli, run};

/// The static surface one file contributes: routes, guards, sinks. The unit
/// the `post-edit` hook measures, using the same rule table as `triage`.
pub fn file_surface(repo: &std::path::Path, path: &str) -> Vec<cmd::triage::classify::Change> {
    let Some(bytes) = repo::source::read_source(&repo.join(path)) else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let scanner = cmd::triage::scan::Scanner::new();
    let found = scanner.scan(path, &text);
    if found.is_empty() {
        return Vec::new();
    }
    let mut hits = std::collections::BTreeMap::new();
    hits.insert(path.to_string(), found);
    cmd::triage::classify::changed(&hits, &Default::default(), &[path.to_string()])
}

/// The triage document for the resolved scope, without printing: what `check`
/// and the hooks compose.
pub fn triage_document(ctx: &repo::Ctx) -> anyhow::Result<serde_json::Value> {
    let (hits, changes, unmeasured) = cmd::triage::collect(ctx, &ctx.scope)?;
    Ok(cmd::triage::report::document(
        ctx,
        &ctx.scope,
        &hits,
        &changes,
        &unmeasured,
    ))
}

/// Whether the triage/scan rule tables read this path.
pub fn measures(path: &str) -> bool {
    cmd::triage::rules::language_for(path).is_some()
}
