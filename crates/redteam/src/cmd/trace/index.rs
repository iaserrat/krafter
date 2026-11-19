//! Every function definition in the repository, by name: the call graph the
//! tracer can follow without a type checker.

use regex::Regex;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) struct Index {
    pub definitions: BTreeMap<String, Vec<(String, usize)>>,
}

impl Index {
    pub(super) fn build(repo: &Path) -> anyhow::Result<Index> {
        let definition = Regex::new(
            r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:export\s+)?(?:default\s+)?(?:fn|def|func|function)\s+([A-Za-z_][A-Za-z0-9_]*)",
        )?;
        let mut definitions: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
        for path in repo::git(repo, &["ls-files"])?.lines() {
            let Some(bytes) = repo::source::read_source(&repo.join(path)) else {
                continue;
            };
            let text = String::from_utf8_lossy(&bytes);
            for capture in definition.captures_iter(&text) {
                let whole = capture.get(0).expect("whole match");
                let line = text[..whole.start()].lines().count() + 1;
                definitions
                    .entry(capture[1].to_string())
                    .or_default()
                    .push((path.to_string(), line));
            }
        }
        Ok(Index { definitions })
    }
}
