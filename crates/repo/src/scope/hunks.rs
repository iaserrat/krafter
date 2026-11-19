//! The git arguments shared by all three diff reads, plus the two parsers: one
//! for `--name-status` rows, one for `-U0` hunk headers.

use super::{PR_REF, RENAME_SIMILARITY, Scope};
use crate::{ChangedFile, HEAD_REF, git};
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

impl Scope {
    /// `diff <prefix> <sides> <path filter>`: the one place a scope becomes git
    /// arguments, so the three reads below cannot drift apart.
    pub(super) fn diff_args(
        &self,
        repo: &Path,
        base: &str,
        prefix: &[&str],
    ) -> Result<Vec<String>> {
        let mut args: Vec<String> = prefix.iter().map(|s| s.to_string()).collect();
        match self {
            Self::Worktree | Self::Session | Self::Paths(_) => args.push(self.before(repo, base)?),
            Self::Staged => args.extend(["--cached".to_string(), HEAD_REF.to_string()]),
            Self::Branch => args.push(format!("{base}...{HEAD_REF}")),
            Self::Commit(rev) => {
                args.push(self.before(repo, base)?);
                args.push(rev.clone());
            }
            Self::Range(_, b) => {
                args.push(self.before(repo, base)?);
                args.push(b.clone());
            }
            Self::Pr(n) => {
                args.push(self.before(repo, base)?);
                args.push(format!("{PR_REF}/{n}"));
            }
        }
        args.extend(self.path_filter().iter().map(|s| s.to_string()));
        Ok(args)
    }
}

/// Run git with owned arguments (the diff args are built, not literals).
pub(super) fn run(repo: &Path, args: &[String]) -> Result<String> {
    let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
    git(repo, &borrowed)
}

/// `diff` prefixes each read uses: paths, after-side line numbers, patch text.
pub(super) const NAME_STATUS: &[&str] = &["diff", "--name-status", RENAME_SIMILARITY];
pub(super) const LINES: &[&str] = &["diff", "-U0", "--no-color"];

pub(super) const TEXT: &[&str] = &["diff", "-U3", "--no-color", RENAME_SIMILARITY];

pub(super) fn untracked(repo: &Path) -> Vec<ChangedFile> {
    let Ok(out) = git(repo, &["ls-files", "--others", "--exclude-standard"]) else {
        return Vec::new();
    };
    out.lines()
        .map(|path| ChangedFile {
            old: String::new(),
            new: path.to_string(),
        })
        .collect()
}

/// After-side line numbers from `git diff -U0`: every line of every `+a,b` hunk.
/// `@@ -a,b +c,d @@` — the after-side range is the second field of the header.
const HUNK_RANGE: usize = 1;

pub(super) fn parse_hunks(diff: &str) -> BTreeMap<String, Vec<u32>> {
    let mut out: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("+++ ") {
            current = rest.strip_prefix("b/").map(str::to_string);
            continue;
        }
        let (Some(path), Some(hunk)) = (current.as_ref(), line.strip_prefix("@@ ")) else {
            continue;
        };
        let Some(counts) = hunk.split(' ').nth(HUNK_RANGE) else {
            continue;
        };
        let Some(body) = counts.strip_prefix('+') else {
            continue;
        };
        let (start, count) = match body.split_once(',') {
            Some((s, c)) => (s.parse::<u32>().ok(), c.parse::<u32>().ok()),
            None => (body.parse::<u32>().ok(), Some(1)),
        };
        if let (Some(start), Some(count)) = (start, count) {
            out.entry(path.clone())
                .or_default()
                .extend(start..start + count);
        }
    }
    out
}
