//! Apply the rule table to a file and return line-numbered hits.

mod hit;
mod route;

use super::rules::{self, Kind, Language, Rule};
use hit::make as make_hit;
use regex::Regex;
use route::line_of;

pub struct Scanner {
    compiled: Vec<(&'static Rule, &'static Language, Regex)>,
}

impl Scanner {
    pub fn new() -> Self {
        let mut compiled = Vec::new();
        for language in rules::LANGUAGES {
            for rule in language.rules {
                let re = Regex::new(rule.pattern)
                    .unwrap_or_else(|e| panic!("rule '{}' does not compile: {e}", rule.pattern));
                compiled.push((rule, language, re));
            }
        }
        Self { compiled }
    }

    pub fn scan(&self, path: &str, text: &str) -> Vec<Hit> {
        let Some(language) = rules::language_for(path) else {
            return Vec::new();
        };
        let mut hits: Vec<Hit> = Vec::new();
        let mut seen: std::collections::BTreeSet<(u32, Kind, usize)> = Default::default();
        for (rule, owner, re) in &self.compiled {
            if owner.name != language.name || !rules::applies(rule, path) {
                continue;
            }
            for m in re.find_iter(text) {
                let line = line_of(text, m.start());
                if !seen.insert((line, rule.kind, m.start())) {
                    continue;
                }
                hits.push(make_hit(rule, path, line, m.as_str(), re, text));
            }
        }
        hits.sort_by_key(|h| (h.line, h.kind));
        hits
    }
}

pub use hit::Hit;

pub type HitsByFile = std::collections::BTreeMap<String, Vec<Hit>>;
