//! Workspace members: the crates the root manifest lists, one directory deep.

use super::manifest::toml_value;
use super::read;
use std::path::Path;

/// Manifests of the crates the root workspace lists, one directory deep.
fn members(repo: &Path) -> Vec<String> {
    let Some(entries) = std::fs::read_dir(repo.join("crates")).ok() else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .map(|e| e.path().join("Cargo.toml"))
        .filter(|p| p.exists())
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect();
    out.sort();
    out
}

/// The first member's package name: better than an empty workspace root name.
pub(super) fn members_name(repo: &Path) -> String {
    members(repo)
        .iter()
        .find_map(|text| toml_value(text, "name"))
        .unwrap_or_else(|| {
            repo.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        })
}

/// `[workspace.package] publish = false` (the root manifest's own value).
pub(super) fn publishes(repo: &Path) -> bool {
    read(repo, "Cargo.toml")
        .and_then(|text| toml_value(&text, "publish"))
        .as_deref()
        != Some("false")
}

/// A workspace publishes when any member does.
pub(super) fn any_member_publishes(repo: &Path) -> bool {
    members(repo)
        .iter()
        .any(|text| toml_value(text, "publish").as_deref() != Some("false"))
}
