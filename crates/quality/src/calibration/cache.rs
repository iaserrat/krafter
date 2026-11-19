//! The cache files themselves: one JSON array of cognitive scores per commit,
//! under `$KRAFTER_HOME/cache/<repo-key>/<commit>.json`.

use std::path::{Path, PathBuf};

/// How far back to look for a cached ancestor before rebuilding.
const ANCESTOR_SCAN: usize = 500;
/// `rev-list` starts with `head` itself, whose entry was already missed.
const FIRST_ANCESTOR: usize = 1;
const CACHE: &str = "cache";
const HOME_FALLBACK: &str = ".krafter";

/// The newest ancestor of `head` that has a cache entry, with its numbers.
pub(super) fn ancestor(repo: &Path, head: &str) -> Option<(String, Vec<f64>)> {
    let limit = format!("-n{ANCESTOR_SCAN}");
    let out = repo::git(repo, &["rev-list", &limit, head]).ok()?;
    out.lines()
        .skip(FIRST_ANCESTOR)
        .find_map(|commit| read(repo, commit).map(|sorted| (commit.to_string(), sorted)))
}

pub(super) fn read(repo: &Path, commit: &str) -> Option<Vec<f64>> {
    let path = dir(repo)?.join(format!("{commit}.json"));
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Write through a temporary file and rename, so a hook never reads a half file.
pub(super) fn write(repo: &Path, commit: &str, sorted: &[f64]) {
    let Some(dir) = dir(repo) else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join(format!("{commit}.json"));
    let tmp = path.with_extension("json.tmp");
    let Ok(bytes) = serde_json::to_vec(sorted) else {
        return;
    };
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

fn home() -> Option<PathBuf> {
    std::env::var_os("KRAFTER_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(HOME_FALLBACK)))
}

fn dir(repo: &Path) -> Option<PathBuf> {
    Some(home()?.join(CACHE).join(key(repo)))
}

/// A stable directory name for a repository path.
pub(super) fn key(repo: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    repo.to_string_lossy().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Delete cache files for repositories other than `repo` (session-start housekeeping).
pub fn prune_other(repo: &Path) {
    let Some(home) = home() else {
        return;
    };
    let keep = key(repo);
    let Ok(entries) = std::fs::read_dir(home.join(CACHE)) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy() == keep {
            continue;
        }
        let _ = std::fs::remove_dir_all(entry.path());
    }
}

/// Warm the cache for `HEAD` without blocking the caller: the hook prints first.
pub fn warm(repo: PathBuf, base: String) {
    std::thread::spawn(move || {
        let ctx = repo::Ctx {
            repo,
            base,
            scope: repo::Scope::Worktree,
        };
        let _ = super::load_or_build(&ctx);
    });
}
