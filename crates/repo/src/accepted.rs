//! `.krafter/accepted` — findings the team has decided are intended. One
//! `<id> <reason>` per line, `#` comments, committed with the repository.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const FILE: &str = ".krafter/accepted";

pub fn path(repo: &Path) -> PathBuf {
    repo.join(FILE)
}

/// Accepted ids with their reason; unreadable file means nothing is accepted.
pub fn load(repo: &Path) -> BTreeMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path(repo)) else {
        return BTreeMap::new();
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (id, reason) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            Some((id.to_string(), reason.trim().to_string()))
        })
        .collect()
}

pub fn ids(repo: &Path) -> BTreeSet<String> {
    load(repo).into_keys().collect()
}

/// Add one id, keeping the file sorted by id; refuses an empty reason.
pub fn add(repo: &Path, id: &str, reason: &str) -> Result<()> {
    let reason = reason.trim();
    if reason.is_empty() {
        anyhow::bail!("krafter accept needs --reason '<why this is intended>'");
    }
    if id.trim().is_empty() || id.contains(char::is_whitespace) {
        anyhow::bail!("krafter accept needs a finding id (q-, c-, s- or r- prefix)");
    }
    let mut entries = load(repo);
    entries.insert(id.to_string(), reason.to_string());
    let mut text = String::from(
        "# Findings krafter was told are intended: one `<id> <reason>` per line.\n\
         # Gates and hooks ignore these. Remove a line to report the finding again.\n",
    );
    for (id, reason) in &entries {
        text.push_str(&format!("{id} {reason}\n"));
    }
    let path = path(repo);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).context("create .krafter")?;
    }
    std::fs::write(&path, text).context("write .krafter/accepted")
}
