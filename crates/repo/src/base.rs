//! Resolve the repo root and the base ref to diff against.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Candidate default branch names, tried in order when none is detected.
const MAIN: &str = "main";
const MASTER: &str = "master";

/// Repo root: an explicit `--repo`, else `git rev-parse`, else the cwd.
pub(crate) fn toplevel(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p);
    }
    match Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
    {
        Ok(o) if o.status.success() => Ok(PathBuf::from(String::from_utf8_lossy(&o.stdout).trim())),
        _ => std::env::current_dir().context("not a git repo; pass --repo"),
    }
}

/// Detected default branch: `origin/HEAD`, else `main`, else `master`.
pub(crate) fn default_base(repo: &Path) -> String {
    if let Some(b) = origin_head(repo) {
        return b;
    }
    for cand in [MAIN, MASTER] {
        if crate::git(repo, &["rev-parse", "--verify", "--quiet", cand]).is_ok() {
            return cand.to_string();
        }
    }
    MAIN.to_string()
}

fn origin_head(repo: &Path) -> Option<String> {
    let out = crate::git(
        repo,
        &["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"],
    )
    .ok()?;
    out.trim()
        .strip_prefix("refs/remotes/origin/")
        .map(String::from)
}
