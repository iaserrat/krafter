//! Per-session hook state: the commit the session started at, and the finding
//! ids already reported to it, so one finding is never repeated within a
//! session. Lives under `$CLAUDE_PLUGIN_DATA/sessions/`.

use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::path::PathBuf;

const SESSIONS: &str = "sessions";
const KEEP_DAYS: u64 = 30;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    /// `HEAD` when the session started; the before side of `--scope session`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub reported: BTreeSet<String>,
}

/// `<plugin data>/sessions`, or None when the host passes no data directory
/// (a plain shell run): hooks then keep no state and `--scope session` falls
/// back to `HEAD`.
pub fn dir() -> Option<PathBuf> {
    let root = std::env::var_os("CLAUDE_PLUGIN_DATA")?;
    Some(PathBuf::from(root).join(SESSIONS))
}

fn path() -> Option<PathBuf> {
    let id = std::env::var("CLAUDE_SESSION_ID").ok()?;
    if id.is_empty() || id.contains(['/', '\\']) {
        return None;
    }
    Some(dir()?.join(format!("{id}.json")))
}

/// The session's state; a missing or unreadable file is an empty state.
pub fn load() -> State {
    path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Write through a temporary file and rename, so a hook never reads a half file.
pub fn save(state: &State) -> Result<()> {
    let Some(path) = path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).context("create session dir")?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(state)?).context("write session state")?;
    std::fs::rename(&tmp, &path).context("replace session state")
}

/// The commit this session started at, when one was recorded.
pub fn base_commit() -> Option<String> {
    load().base
}

/// Record a finding id as reported; false when it already was. A failed write is
/// not a reason to report twice in one turn, so the answer stays true.
pub fn first_report(id: &str) -> bool {
    let mut state = load();
    if !state.reported.insert(id.to_string()) {
        return false;
    }
    let _ = save(&state);
    true
}

/// Delete session files untouched for longer than the retention window.
pub fn prune() {
    let Some(dir) = dir() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_secs(KEEP_DAYS * 86_400);
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .map(|m| m < cutoff)
            .unwrap_or(false);
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
