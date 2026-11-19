//! The work queue's ordering, commands and placeholders.

mod ordering;
mod steps;

use super::Step;
use crate::cmd::scan::Finding;
use crate::cmd::scan::rules::Rule;
use std::collections::BTreeMap;

pub(super) fn finding(id: &str, rule: &'static Rule, path: &str, line: u32) -> Finding {
    Finding {
        id: id.into(),
        accepted: false,
        symbol: "handler".into(),
        rule,
        path: path.into(),
        line,
        evidence: "db.query(`...`) ".into(),
        confidence: "high",
        via: Vec::new(),
    }
}

pub(super) fn rule(
    class: &'static str,
    severity: &'static str,
    probe: &'static str,
) -> &'static Rule {
    Box::leak(Box::new(Rule {
        class,
        cwe: "CWE-89",
        severity,
        sink: "",
        safe: "",
        taint: crate::cmd::scan::rules::Taint::Required,
        probe,
    }))
}

pub(super) fn no_routes() -> crate::cmd::plan::routes::Routes {
    BTreeMap::new()
}

pub(super) fn commands(steps: &[Step]) -> Vec<String> {
    steps.iter().map(|s| s.command.clone()).collect()
}
