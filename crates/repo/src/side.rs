//! Which copy of a file a measurement reads: the working tree, the index, or a
//! git revision. A scope names both sides, so "the change" is one object rather
//! than an assumption that the tree is clean.

use crate::{blob_at, source};
use std::path::Path;

pub enum Side {
    Worktree,
    Index,
    Rev(String),
}

impl Side {
    /// Guarded bytes of repo-relative `path` on this side; None when it does not
    /// exist there, is binary, or is oversized.
    pub fn read(&self, repo: &Path, path: &str) -> Option<Vec<u8>> {
        match self {
            Self::Worktree => source::read_source(&repo.join(path)),
            Self::Index => index_blob(repo, path).and_then(source::guard_bytes),
            Self::Rev(rev) => blob_at(repo, rev, path).and_then(source::guard_bytes),
        }
    }
}

fn index_blob(repo: &Path, path: &str) -> Option<Vec<u8>> {
    crate::git(repo, &["show", &format!(":{path}")])
        .ok()
        .map(String::into_bytes)
}
