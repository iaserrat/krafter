//! TypeScript/JavaScript: the `exports`/`main`/`types` entry points, then the
//! `export ... from` chain that follows them.

use super::{Reach, relative};
use std::path::{Path, PathBuf};

/// Keys a `package.json` names its entry points under, in read order.
const ENTRY_KEYS: &[&str] = &[
    "\"main\"",
    "\"module\"",
    "\"types\"",
    "\"import\"",
    "\"require\"",
];
/// Conventional entry files, for a package.json that names none.
const CONVENTIONAL: &[&str] = &["src/index.ts", "src/index.js", "index.ts", "index.js"];

pub(super) fn walk(repo: &Path, reach: &mut Reach) {
    let entries = package_entries(repo);
    reach.known = !entries.is_empty();
    let mut queue: Vec<PathBuf> = entries
        .iter()
        .map(|e| repo.join(e))
        .filter(|p| p.exists())
        .collect();
    while let Some(file) = queue.pop() {
        let file_rel = relative(repo, &file);
        if reach.exported.contains_key(&file_rel) {
            continue;
        }
        reach
            .exported
            .insert(file_rel.clone(), format!("{file_rel}:1"));
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for line in text.lines() {
            let Some(rest) = line.trim_start().strip_prefix("export ") else {
                continue;
            };
            match rest.split_once(" from ") {
                Some((_, spec)) => {
                    let target = spec.trim().trim_matches(['\'', '"', ';']);
                    if target.starts_with('.')
                        && let Some(child) = resolve(&file, target)
                    {
                        queue.push(child);
                    }
                }
                None => reach.reexported.extend(super::names::export(rest)),
            }
        }
    }
}

fn package_entries(repo: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(repo.join("package.json")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if text.contains("\"exports\"") || text.contains("\"main\"") || text.contains("\"types\"") {
        for key in ENTRY_KEYS {
            if let Some(at) = text.find(key) {
                let rest = &text[at + key.len()..];
                if let Some(start) = rest.find('"')
                    && let Some(end) = rest[start + 1..].find('"')
                {
                    out.push(rest[start + 1..start + 1 + end].to_string());
                }
            }
        }
    }
    out.extend(
        CONVENTIONAL
            .iter()
            .filter(|p| repo.join(p).exists())
            .map(|p| p.to_string()),
    );
    out.sort();
    out.dedup();
    out
}

/// A relative import to a file that exists, trying the usual extensions.
fn resolve(from: &Path, spec: &str) -> Option<PathBuf> {
    let base = from.parent()?.join(spec.trim_start_matches("./"));
    let candidates = [
        base.clone(),
        base.with_extension("ts"),
        base.with_extension("tsx"),
        base.with_extension("js"),
        base.join("index.ts"),
        base.join("index.js"),
    ];
    candidates.into_iter().find(|c| c.is_file())
}
