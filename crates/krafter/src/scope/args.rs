//! The skill's arguments to a scope: a base ref, a `pr:<n>`, or a path list.

use std::path::Path;

#[derive(clap::Args)]
pub struct Args {
    /// Skill this preamble is for: check, quality, contract or red-team.
    pub(crate) skill: Option<String>,

    /// The user's slash-command arguments: a base ref, `pr:<n>`, or paths.
    #[arg(trailing_var_arg = true)]
    pub(crate) args: Vec<String>,

    /// Repo root (default: git toplevel of the current directory).
    #[arg(long)]
    pub(crate) repo: Option<std::path::PathBuf>,
}

/// Turn the skill's arguments into a base ref and a scope. A git ref sets the
/// base, a `pr:<n>` sets the PR scope, a path list sets `paths:`.
pub(super) struct Resolution {
    pub base: Option<String>,
    pub scope: String,
}

pub(super) fn resolution(args: &[String]) -> Resolution {
    let joined = args.join(" ").trim().to_string();
    if joined.is_empty() {
        return Resolution {
            base: None,
            scope: "worktree".to_string(),
        };
    }
    if joined.starts_with("pr:") {
        return Resolution {
            base: None,
            scope: joined,
        };
    }
    if joined.starts_with("range:") || joined.starts_with("commit:") {
        return Resolution {
            base: None,
            scope: joined,
        };
    }
    let words: Vec<&str> = joined.split_whitespace().collect();
    if words.iter().all(|w| Path::new(w).exists()) {
        return Resolution {
            base: None,
            scope: format!("paths:{}", words.join(",")),
        };
    }
    let head = words[0].to_string();
    Resolution {
        base: Some(head),
        scope: "worktree".to_string(),
    }
}
