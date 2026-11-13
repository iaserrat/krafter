//! Read a file's bytes at a specific ref, without touching the working tree.

use std::path::Path;
use std::process::Command;

/// Raw bytes of repo-relative `path` at `rev`; None if absent there (or git fails).
/// Unguarded: pass the result through `source::guard_bytes` before parsing.
pub fn blob_at(repo: &Path, rev: &str, path: &str) -> Option<Vec<u8>> {
    let spec = format!("{rev}:{path}");
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["show", &spec])
        .output()
        .ok()?;
    if out.status.success() {
        Some(out.stdout)
    } else {
        None
    }
}
