//! One file through the rule table, with the taint check each rule asks for.

use super::report::{self, Finding};
use super::rules::{self, Taint};
use super::taint;
use super::{line_of, rank};
use regex::Regex;

/// One file, no filtering: the unit the tests drive.
#[cfg(test)]
pub(super) fn run_file(path: &str, text: &str) -> Vec<Finding> {
    match super::rules::lang_for(path) {
        Some(lang) => scan_file(path, text, lang, rank("low"), None),
        None => Vec::new(),
    }
}

pub(super) fn scan_file(
    path: &str,
    text: &str,
    lang: &'static rules::Lang,
    min_rank: usize,
    classes: Option<&[String]>,
) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let sources = taint::sources(lang.sources);
    let mut out = Vec::new();
    for rule in lang.rules() {
        if rank(rule.severity) > min_rank {
            continue;
        }
        if let Some(classes) = classes
            && !classes.iter().any(|c| c == rule.class)
        {
            continue;
        }
        let sink = Regex::new(rule.sink).expect("sink pattern");
        let safe = (!rule.safe.is_empty()).then(|| Regex::new(rule.safe).expect("safe pattern"));
        for m in sink.find_iter(text) {
            let line = line_of(text, m.start());
            let statement = taint::statement(&lines, line as usize - 1);
            if safe.as_ref().is_some_and(|safe| safe.is_match(&statement)) {
                continue;
            }
            let flow = match rule.taint {
                Taint::None => Some(taint::Flow {
                    via: Vec::new(),
                    direct: true,
                }),
                Taint::Optional => Some(
                    taint::flow(
                        &lines,
                        line as usize - 1,
                        sources,
                        lang.boundary,
                        safe.as_ref(),
                        lang.family,
                    )
                    .unwrap_or(taint::Flow {
                        via: vec![
                            "no request input found in this function; confirm the entry point"
                                .into(),
                        ],
                        direct: false,
                    }),
                ),
                Taint::Required => taint::flow(
                    &lines,
                    line as usize - 1,
                    sources,
                    lang.boundary,
                    safe.as_ref(),
                    lang.family,
                ),
            };
            let Some(flow) = flow else {
                continue;
            };
            let mut finding = report::finding(rule, path, line, &statement, flow.via);
            finding.symbol = repo::id::enclosing(text, line).unwrap_or_default();
            out.push(finding);
        }
    }
    out.sort_by_key(|f| (f.line, f.rule.class));
    out.dedup_by(|a, b| a.line == b.line && a.rule.class == b.rule.class);
    out
}
