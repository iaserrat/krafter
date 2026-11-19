//! Rust: walk `mod`/`pub mod` from each crate's `lib.rs`/`main.rs`, following
//! `pub use`. A workspace root has no source of its own, so every member runs.

use super::{Reach, relative, root_file};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(super) fn walk(repo: &Path, reach: &mut Reach) {
    let mut crates: Vec<PathBuf> = Vec::new();
    if root_file(repo).is_some() {
        crates.push(repo.to_path_buf());
    }
    if let Ok(entries) = std::fs::read_dir(repo.join("crates")) {
        crates.extend(entries.flatten().map(|e| e.path()));
    }
    for krate in crates {
        krate_at(repo, &krate, reach);
    }
}

fn krate_at(repo: &Path, dir: &Path, reach: &mut Reach) {
    let Some(root) = root_file(dir) else {
        return;
    };
    reach.known = true;
    let root_rel = relative(repo, &root);
    reach
        .exported
        .insert(root_rel.clone(), format!("{root_rel}:1"));
    let mut queue = vec![root];
    let mut seen = BTreeSet::new();
    while let Some(file) = queue.pop() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let file_rel = relative(repo, &file);
        let is_exported = reach.exported.contains_key(&file_rel);
        for (line, declaration) in text.lines().enumerate() {
            let trimmed = declaration.trim_start();
            let public = trimmed.starts_with("pub mod ");
            if (public || trimmed.starts_with("mod "))
                && let Some(name) = module_of(trimmed)
            {
                let child = sibling(&file, &name);
                if child.exists() {
                    if public && is_exported {
                        let child_rel = relative(repo, &child);
                        reach
                            .exported
                            .insert(child_rel, format!("{file_rel}:{}", line + 1));
                    }
                    queue.push(child);
                }
            }
            if is_exported && let Some(rest) = trimmed.strip_prefix("pub use ") {
                reach.reexported.extend(super::names::reexport(rest));
            }
        }
    }
}

/// The name a `mod x;` or `pub mod x;` declares.
fn module_of(line: &str) -> Option<String> {
    let rest = line
        .strip_prefix("pub mod ")
        .or_else(|| line.strip_prefix("mod "))?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

fn sibling(file: &Path, module: &str) -> PathBuf {
    let parent = file.parent().unwrap_or(Path::new("."));
    let flat = parent.join(format!("{module}.rs"));
    if flat.exists() {
        return flat;
    }
    parent.join(module).join("mod.rs")
}
