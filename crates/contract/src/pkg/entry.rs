//! Where a package's public surface starts, per packaging tool.

use super::{APPLICATION, LIBRARY, Package, SERVICE, SERVICE_HINTS};
use std::path::Path;

/// Where each tool's public surface starts, on top of the shared entry hints.
const CARGO_ENTRIES: &[&str] = &["src/lib.rs", "src/main.rs"];
const NPM_ENTRIES: &[&str] = &["index.js", "index.ts", "src/index.ts", "src/index.js"];
const PYTHON_ENTRIES: &[&str] = &["__init__.py", "src/__init__.py"];
const SHARED_ENTRIES: &[&str] = &["src/bin", "server", "cmd/server"];

pub(super) fn of(repo: &Path, tool: &str) -> Vec<String> {
    let own: &[&str] = match tool {
        "cargo" => CARGO_ENTRIES,
        "npm" => NPM_ENTRIES,
        "python" => PYTHON_ENTRIES,
        _ => &[],
    };
    let mut out: Vec<String> = own
        .iter()
        .chain(SHARED_ENTRIES)
        .filter(|p| repo.join(p).exists())
        .map(|p| p.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// A service ships a server entry point or a wire contract; a library publishes
/// a package; everything else is an application.
pub(super) fn kind(repo: &Path, published: bool) -> &'static str {
    if SERVICE_HINTS.iter().any(|hint| repo.join(hint).exists()) {
        return SERVICE;
    }
    if published { LIBRARY } else { APPLICATION }
}

/// The Cargo-shaped package, which every field but `kind` and the entries knows.
pub(super) fn build(
    base_version: Option<String>,
    tool: &'static str,
    name: String,
    published: bool,
    version: Option<String>,
    manifest: &str,
) -> Package {
    Package {
        kind: APPLICATION,
        name,
        manifest: Some(manifest.to_string()),
        tool,
        published,
        base_version,
        head_version: version,
        entry_points: Vec::new(),
    }
}
