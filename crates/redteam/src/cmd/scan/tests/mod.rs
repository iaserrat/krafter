//! The rule table over real code: what is caught, what is cleared.

mod bindings;
mod rules;
mod sinks;

use super::file::run_file;

pub(super) fn scan(path: &str, text: &str) -> Vec<serde_json::Value> {
    run_file(path, text)
        .into_iter()
        .map(|f| {
            serde_json::json!({
                "class": f.rule.class, "line": f.line, "severity": f.rule.severity,
                "cwe": f.rule.cwe, "probe": f.rule.probe, "confidence": f.confidence,
            })
        })
        .collect()
}

pub(super) fn classes(path: &str, text: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = run_file(path, text)
        .into_iter()
        .map(|f| f.rule.class)
        .collect();
    out.sort();
    out.dedup();
    out
}
