//! The three reads of a scope: changed paths, changed line numbers, and the
//! patch text itself.

use super::Scope;
use super::hunks::{LINES, NAME_STATUS, TEXT, parse_hunks, run, untracked};
use crate::ChangedFile;
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

impl Scope {
    pub(super) fn path_filter(&self) -> Vec<&str> {
        match self {
            Self::Paths(globs) => globs.iter().map(String::as_str).collect(),
            _ => Vec::new(),
        }
    }

    pub fn changed_files(&self, repo: &Path, base: &str) -> Result<Vec<ChangedFile>> {
        let args = self.diff_args(repo, base, NAME_STATUS)?;
        let out = run(repo, &args)?;
        let mut files: Vec<ChangedFile> = out.lines().filter_map(crate::diff::parse_row).collect();
        // A paths scope names part of the working tree, so its untracked files
        // count too: they are the change, and the after side is the tree.
        if matches!(self, Self::Worktree | Self::Session | Self::Paths(_)) {
            files.extend(untracked(repo));
        }
        Ok(files)
    }

    /// Changed lines per file (after-side line numbers), so a static finding can
    /// be attributed to the scope. Files the scope touched but cannot attribute
    /// lines to (untracked, or a binary diff) are absent from the map.
    pub fn changed_lines(&self, repo: &Path, base: &str) -> Result<BTreeMap<String, Vec<u32>>> {
        let args = self.diff_args(repo, base, LINES)?;
        Ok(parse_hunks(&run(repo, &args)?))
    }

    /// `git diff` text for the scope, for probes written as greps over a patch.
    pub fn diff_text(&self, repo: &Path, base: &str) -> Result<String> {
        let args = self.diff_args(repo, base, TEXT)?;
        run(repo, &args)
    }
}
