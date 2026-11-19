//! The two refs a scope compares, and the side each half reads from.

use super::{EMPTY_TREE, PR_REF, Scope};
use crate::side::Side;
use crate::{HEAD_REF, git};
use anyhow::{Result, bail};
use std::path::Path;

impl Scope {
    /// The rev the before side is read at. A session with no recorded base
    /// compares the working tree against `HEAD`.
    pub fn before(&self, repo: &Path, base: &str) -> Result<String> {
        Ok(match self {
            Self::Worktree | Self::Branch | Self::Paths(_) => {
                git(repo, &["merge-base", base, HEAD_REF])?
                    .trim()
                    .to_string()
            }
            Self::Session => crate::session::base_commit().unwrap_or(HEAD_REF.to_string()),
            Self::Staged => HEAD_REF.to_string(),
            Self::Commit(rev) => {
                let parent = format!("{rev}^");
                if git(repo, &["rev-parse", "--verify", "--quiet", &parent]).is_ok() {
                    parent
                } else {
                    EMPTY_TREE.to_string()
                }
            }
            Self::Range(a, b) => git(repo, &["merge-base", a, b])?.trim().to_string(),
            Self::Pr(n) => {
                let head = fetch_pr(repo, *n)?;
                git(repo, &["merge-base", base, &head])?.trim().to_string()
            }
        })
    }

    /// The side the after half of every comparison reads.
    pub fn after_side(&self) -> Side {
        match self {
            Self::Worktree | Self::Session | Self::Paths(_) => Side::Worktree,
            Self::Staged => Side::Index,
            Self::Branch => Side::Rev(HEAD_REF.to_string()),
            Self::Commit(rev) => Side::Rev(rev.clone()),
            Self::Range(_, b) => Side::Rev(b.clone()),
            Self::Pr(n) => Side::Rev(format!("{PR_REF}/{n}")),
        }
    }

    /// The side the before half reads; `base` is the group's `--base`.
    pub fn before_side(&self, repo: &Path, base: &str) -> Result<Side> {
        Ok(Side::Rev(self.before(repo, base)?))
    }
}

/// Fetch a PR's head into `refs/krafter/pr/<n>` through `gh`, and return the ref.
fn fetch_pr(repo: &Path, n: u32) -> Result<String> {
    let head = format!("{PR_REF}/{n}");
    if git(repo, &["rev-parse", "--verify", "--quiet", &head]).is_ok() {
        return Ok(head);
    }
    let out = std::process::Command::new("gh")
        .current_dir(repo)
        .args([
            "pr",
            "view",
            &n.to_string(),
            "--json",
            "headRefOid",
            "-q",
            ".headRefOid",
        ])
        .output()
        .map_err(|_| anyhow::anyhow!("--scope pr:<n> needs the gh CLI on PATH"))?;
    if !out.status.success() {
        bail!(
            "gh pr view {n} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    git(repo, &["fetch", "--no-tags", "origin", &sha])?;
    git(repo, &["update-ref", &head, &sha])?;
    Ok(head)
}
