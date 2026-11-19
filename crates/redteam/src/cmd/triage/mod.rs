//! `krafter red-team triage` — the static half: what the app exposes, and which
//! of it the change touched. No network.

mod args;
pub(crate) mod classify;
pub(crate) mod report;
pub mod rules;
pub(crate) mod scan;

#[cfg(test)]
mod tests;

pub use args::Args;

use report::emit;
use std::collections::BTreeMap;

pub fn run(_args: Args, ctx: &repo::Ctx) -> anyhow::Result<()> {
    let scope = &ctx.scope;
    let (hits, changes, unmeasured) = collect(ctx, scope)?;
    emit(ctx, scope, &hits, &changes, &unmeasured);
    Ok(())
}

/// The route table and the changed surface, without printing.
pub(crate) fn collect(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
) -> anyhow::Result<(scan::HitsByFile, Vec<classify::Change>, Vec<String>)> {
    let files = scope.changed_files(&ctx.repo, &ctx.base)?;
    let lines = scope.changed_lines(&ctx.repo, &ctx.base)?;
    let changed_paths: Vec<String> = files
        .iter()
        .filter(|f| !f.new.is_empty())
        .map(|f| f.new.clone())
        .collect();

    let scanner = scan::Scanner::new();
    let mut hits: scan::HitsByFile = BTreeMap::new();
    for path in sources(&ctx.repo, &changed_paths) {
        if rules::language_for(&path).is_none() || rules::is_test_path(&path) {
            continue;
        }
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(&path)) else {
            continue;
        };
        let found = scanner.scan(&path, &String::from_utf8_lossy(&bytes));
        if !found.is_empty() {
            hits.insert(path, found);
        }
    }
    let changes = classify::changed(&hits, &lines, &changed_paths);
    let unmeasured: Vec<String> = changed_paths
        .iter()
        .filter(|p| {
            let ext = p.rsplit('.').next().unwrap_or("");
            rules::language_for(p).is_none()
                && crate::cmd::exts::UNSUPPORTED_CODE_EXTS.contains(&ext)
        })
        .cloned()
        .collect();
    eprintln!(
        "krafter: triage: scope {} ({} changed file(s)), {} route(s), {} change(s)",
        scope.label(),
        changed_paths.len(),
        hits.values()
            .flatten()
            .filter(|h| h.kind == rules::Kind::Route)
            .count(),
        changes.len()
    );
    Ok((hits, changes, unmeasured))
}

/// Tracked files plus the scope's new files: routes often live outside the diff.
fn sources(repo: &std::path::Path, changed: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = repo::git(repo, &["ls-files"])
        .map(|out| out.lines().map(str::to_string).collect())
        .unwrap_or_default();
    for path in changed {
        if !paths.contains(path) {
            paths.push(path.clone());
        }
    }
    paths.sort();
    paths.dedup();
    paths
}
