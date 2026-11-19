//! Which of the app's static facts the change touched, with a stable id.

use super::scan::Hit;
use std::collections::BTreeMap;

pub struct Change {
    pub id: String,
    pub path: String,
    pub line: u32,
    pub class: &'static str,
    pub framework: &'static str,
    pub method: Option<String>,
    pub route: Option<String>,
    pub detail: String,
}

/// A hit belongs to the change when its line is one the scope touched. A file
/// with no attributable lines (new and untracked) counts whole.
pub fn changed(
    hits: &BTreeMap<String, Vec<Hit>>,
    lines: &BTreeMap<String, Vec<u32>>,
    files: &[String],
) -> Vec<Change> {
    let mut out = Vec::new();
    let mut seen: BTreeMap<(String, String, String), u32> = BTreeMap::new();
    for path in files {
        let Some(file_hits) = hits.get(path) else {
            continue;
        };
        let touched = lines.get(path);
        for hit in file_hits {
            if let Some(touched) = touched
                && !touched.contains(&hit.line)
            {
                continue;
            }
            let key = (
                hit.kind.as_str().to_string(),
                path.clone(),
                hit.symbol.clone(),
            );
            let n = seen.entry(key).or_insert(0);
            let id = repo::id::make('r', hit.kind.as_str(), path, &hit.symbol, *n);
            *n += 1;
            out.push(Change {
                id,
                path: path.clone(),
                line: hit.line,
                class: hit.kind.as_str(),
                framework: hit.framework,
                method: hit.method.clone(),
                route: hit.route.clone(),
                detail: hit.detail.clone(),
            });
        }
    }
    out.sort_by(|a, b| (a.path.as_str(), a.line, a.class).cmp(&(b.path.as_str(), b.line, b.class)));
    out
}
