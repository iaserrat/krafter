//! `krafter accept` — record that a finding is intended, so every gate and hook
//! stops reporting it. The file is `.krafter/accepted`, committed with the repo.

use crate::json;
use anyhow::Result;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// Finding id to accept (q-, c-, s- or r- prefix).
    id: Option<String>,

    /// Why it is intended. Required with an id, refused when empty.
    #[arg(long)]
    reason: Option<String>,

    /// Print the recorded findings as JSON instead of adding one.
    #[arg(long)]
    list: bool,

    /// Repo root (default: git toplevel of the current directory).
    #[arg(long)]
    repo: Option<PathBuf>,
}

pub fn run(a: Args) -> Result<()> {
    let repo_ctx = repo::Flags {
        repo: a.repo,
        base: None,
        scope: None,
    }
    .resolve()?;
    if a.list {
        return list(&repo_ctx.repo);
    }
    let (Some(id), Some(reason)) = (a.id.as_deref(), a.reason.as_deref()) else {
        anyhow::bail!("krafter accept <id> --reason '<why this is intended>', or --list");
    };
    repo::accepted::add(&repo_ctx.repo, id, reason)?;
    json::emit(&serde_json::json!({
        "tool": "accept",
        "schema": "krafter.accept/v1",
        "id": id,
        "reason": reason,
        "file": ".krafter/accepted",
    }));
    Ok(())
}

/// Every recorded finding, with `stale: true` when no current candidate carries
/// its id any more, so a dead acceptance can be removed.
fn list(repo: &std::path::Path) -> Result<()> {
    let accepted = repo::accepted::load(repo);
    let current = current_ids(repo);
    let rows: Vec<serde_json::Value> = accepted
        .iter()
        .map(|(id, reason)| {
            serde_json::json!({"id": id, "reason": reason, "stale": !current.contains(id)})
        })
        .collect();
    json::emit(&serde_json::json!({
        "tool": "accept",
        "schema": "krafter.accept/v1",
        "accepted": rows,
    }));
    Ok(())
}

/// The ids the current scope produces, across all three groups.
fn current_ids(repo: &std::path::Path) -> std::collections::BTreeSet<String> {
    let Ok(ctx) = repo::Flags {
        repo: Some(repo.to_path_buf()),
        base: None,
        scope: None,
    }
    .resolve() else {
        return Default::default();
    };
    let mut ids = std::collections::BTreeSet::new();
    if let Ok(doc) = quality::cmd::assess::document(&Default::default(), &ctx) {
        collect(&doc["candidates"], &mut ids);
    }
    if let Ok(doc) = contract::cmd::assess::document(&Default::default(), &ctx) {
        collect(&doc["candidates"], &mut ids);
    }
    if let Ok(doc) = redteam::triage_document(&ctx) {
        collect(&doc["changed"], &mut ids);
    }
    ids
}

fn collect(items: &serde_json::Value, ids: &mut std::collections::BTreeSet<String>) {
    if let Some(rows) = items.as_array() {
        for row in rows {
            if let Some(id) = row["id"].as_str() {
                ids.insert(id.to_string());
            }
        }
    }
}
