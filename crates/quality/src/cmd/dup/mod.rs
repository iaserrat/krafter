//! Diff-scoped duplication. Tokenizes every tracked file, finds cross-file
//! clones, and (in branch scope) keeps only groups a branch-changed file
//! participates in — i.e. duplication the branch introduced, including copies
//! of pre-existing repo code.

pub mod args;
pub mod detect;
pub mod extend;
pub mod fingerprint;
mod ids;
pub mod keywords;
pub mod lex;
pub mod model;
pub mod region;
pub mod token;

pub use args::Args;

use crate::cmd::{self, Ctx};
use crate::git;
use detect::{FileTokens, detect};
use rust_code_analysis::get_language_for_file;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;
use token::tokenize;

pub fn run(a: Args, ctx: &Ctx) -> anyhow::Result<()> {
    cmd::emit(&document(&a, ctx)?);
    Ok(())
}

/// The same result without printing: `check` composes documents.
pub fn document(a: &Args, ctx: &Ctx) -> anyhow::Result<serde_json::Value> {
    if a.k == 0 || a.min_tokens == 0 || a.min_lines == 0 {
        anyhow::bail!("--k, --min-tokens, and --min-lines must each be >= 1");
    }
    let listing = repo::git(&ctx.repo, &["ls-files"])?;
    let type2 = !a.type1;
    let mut files = Vec::new();
    for rel in listing.lines() {
        let Some(lang) = get_language_for_file(Path::new(rel)) else {
            continue;
        };
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(rel)) else {
            continue;
        };
        let name = format!("{lang:?}");
        let toks = tokenize(&bytes, ids::comment_style(&name), type2);
        files.push(FileTokens {
            path: rel.to_string(),
            lang: name,
            lines: toks.iter().map(|t| t.line).collect(),
            kg: fingerprint::kgrams(&toks.iter().map(|t| t.hash).collect::<Vec<_>>(), a.k),
        });
    }
    let mut groups = detect(&files, a.k, a.min_tokens, a.min_lines);
    let branch: HashSet<String> = if a.all {
        HashSet::new()
    } else {
        git::changed_paths(ctx)
            .unwrap_or_default()
            .into_iter()
            .collect()
    };
    if !a.all {
        groups.retain(|g| g.members.iter().any(|m| branch.contains(&m.path)));
    }
    let accepted = repo::accepted::ids(&ctx.repo);
    ids::identify(&mut groups, &accepted);
    Ok(json!({
        "command": "dup",
        "schema": "krafter.quality.dup/v2",
        "scope": if a.all { "repo" } else { ctx.scope.label() },
        "params": { "k": a.k, "min_tokens": a.min_tokens, "min_lines": a.min_lines, "type2": type2 },
        "clone_groups": groups,
    }))
}
