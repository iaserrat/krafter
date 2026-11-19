//! Go and Python: both publish by convention rather than by an export chain, so
//! the rule is a path or an `__all__` list rather than a walk.

use super::{Reach, relative};
use std::path::Path;

/// Go: an exported identifier outside `internal/` is public.
pub(super) fn go(repo: &Path, reach: &mut Reach) {
    let Ok(out) = repo::git(repo, &["ls-files"]) else {
        return;
    };
    reach.known = out.lines().any(|p| p.ends_with(".go"));
    for path in out.lines().filter(|p| p.ends_with(".go")) {
        if path.contains("/internal/") || path.starts_with("internal/") {
            continue;
        }
        reach.exported.insert(path.to_string(), format!("{path}:1"));
    }
}

/// Python: names in `__init__.py`'s `__all__` are the public surface; a leading
/// underscore is never public.
pub(super) fn python(repo: &Path, reach: &mut Reach) {
    let init = ["__init__.py", "src/__init__.py"]
        .iter()
        .map(|p| repo.join(p))
        .find(|p| p.exists());
    let Some(init) = init else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(&init) else {
        return;
    };
    reach.known = true;
    reach
        .exported
        .insert(relative(repo, &init), "declared".to_string());
    reach.reexported.extend(all_list(&text));
}

fn all_list(text: &str) -> Vec<String> {
    let Some(at) = text.find("__all__") else {
        return Vec::new();
    };
    let body = text[at..]
        .split_once('[')
        .and_then(|(_, rest)| rest.split_once(']').map(|(body, _)| body))
        .unwrap_or("");
    body.split(',')
        .map(|n| n.trim().trim_matches(['\'', '"']).to_string())
        .filter(|n| !n.is_empty())
        .collect()
}
