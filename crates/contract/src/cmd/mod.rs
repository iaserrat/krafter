pub mod assess;
pub mod surface;

use repo::source;

use crate::surface::{FileSurface, extract};
use std::path::Path;

pub use repo::Ctx;

const ABSENT: &str = "absent";

/// Contract surface of `path` at git `rev` (the base side of a comparison).
/// A missing/binary/oversized blob yields an empty surface, so a newly added
/// file simply has nothing on its base side.
pub fn surface_at(repo: &Path, rev: &str, path: &str) -> FileSurface {
    repo::blob_at(repo, rev, path)
        .and_then(source::guard_bytes)
        .map(|b| extract(Path::new(path), b))
        .unwrap_or_else(|| unread(path, ABSENT))
}

/// Contract surface of `path` in the working tree (the after side). Empty if the
/// file is gone (deleted) or unreadable.
pub fn surface_worktree(repo: &Path, path: &str) -> FileSurface {
    source::read_source(&repo.join(path))
        .map(|b| extract(Path::new(path), b))
        .unwrap_or_else(|| unread(path, ABSENT))
}

/// An empty, unparsed surface for a file that could not be read; `lang` says why.
pub fn unread(path: &str, lang: &str) -> FileSurface {
    FileSurface {
        path: path.to_string(),
        lang: lang.to_string(),
        parse_ok: false,
        vis_supported: false,
        symbols: Vec::new(),
    }
}

/// Emit the single JSON result document to stdout (the agent parses this).
pub fn emit(v: &serde_json::Value) {
    println!(
        "{}",
        serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string())
    );
}
