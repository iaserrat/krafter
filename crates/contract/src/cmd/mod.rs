pub mod assess;
pub mod callers;
pub mod surface;

use crate::surface::{FileSurface, extract};
use std::path::Path;

pub use repo::Ctx;

const ABSENT: &str = "absent";

/// Contract surface of `path` on one side of the comparison. A missing,
/// binary or oversized file yields an empty surface, so a newly added file
/// simply has nothing on its base side.
pub fn surface_on(side: &repo::Side, repo: &Path, path: &str) -> FileSurface {
    side.read(repo, path)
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
