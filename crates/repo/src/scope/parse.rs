//! `--scope <value>` to a `Scope`, and back to the word the user typed.

use super::Scope;
use anyhow::{Result, bail};

impl Scope {
    pub fn parse(raw: &str) -> Result<Self> {
        if let Some(rev) = raw.strip_prefix("commit:") {
            return Ok(Self::Commit(rev.to_string()));
        }
        if let Some(spec) = raw.strip_prefix("range:") {
            let (a, b) = spec
                .split_once("..")
                .ok_or_else(|| anyhow::anyhow!("--scope range:<a>..<b>"))?;
            return Ok(Self::Range(a.to_string(), b.to_string()));
        }
        if let Some(globs) = raw.strip_prefix("paths:") {
            let globs: Vec<String> = globs
                .split(',')
                .map(str::trim)
                .filter(|g| !g.is_empty())
                .map(str::to_string)
                .collect();
            if globs.is_empty() {
                bail!("--scope paths:<glob>[,<glob>...]");
            }
            return Ok(Self::Paths(globs));
        }
        if let Some(n) = raw.strip_prefix("pr:") {
            return Ok(Self::Pr(n.parse().map_err(|_| {
                anyhow::anyhow!("--scope pr:<number> (got 'pr:{n}')")
            })?));
        }
        match raw {
            "worktree" => Ok(Self::Worktree),
            "staged" => Ok(Self::Staged),
            "branch" => Ok(Self::Branch),
            "session" => Ok(Self::Session),
            other => bail!(
                "unknown --scope '{other}' (worktree|staged|branch|session|commit:<rev>|range:<a>..<b>|paths:<glob>|pr:<n>)"
            ),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::Staged => "staged",
            Self::Branch => "branch",
            Self::Session => "session",
            Self::Commit(_) => "commit",
            Self::Range(_, _) => "range",
            Self::Paths(_) => "paths",
            Self::Pr(_) => "pr",
        }
    }
}
