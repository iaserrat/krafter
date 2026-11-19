//! Findings to ordered steps: the probe, the command, and what the plan cannot
//! know yet.

use super::routes::{Routes, nearest_route};
use super::step::Step;
use super::steps;
use crate::cmd::scan;
use std::collections::BTreeMap;

const SEVERITY_ORDER: &[&str] = &["critical", "high", "medium", "low"];
/// Severity rank for a severity the table does not name: last.
const UNRANKED: usize = 9;

pub(super) fn build(
    findings: &[scan::Finding],
    routes: &Routes,
    statuses: &BTreeMap<String, String>,
    base_url: Option<&str>,
    has_b: bool,
) -> Vec<Step> {
    let mut steps: Vec<Step> = findings
        .iter()
        .filter_map(|f| {
            let template = steps::template(f.rule.class)?;
            let hint = nearest_route(routes.get(&f.path), f.line);
            let mut missing: Vec<&'static str> = template
                .needs
                .iter()
                .copied()
                .filter(|need| match *need {
                    "base_url" => base_url.is_none(),
                    "route" => hint.is_none(),
                    "identity_b" => !has_b,
                    _ => true,
                })
                .collect();
            missing.sort();
            missing.dedup();
            let route = hint
                .as_ref()
                .map(|h| h.path.clone())
                .unwrap_or("<ROUTE>".into());
            let command = template
                .command
                .replace("$BASE", base_url.unwrap_or("$BASE_URL"))
                .replace("<ROUTE>", &route);
            // A manual step is an instruction, not a probe invocation: prefixing
            // it with `krafter red-team` would turn it into a shell comment.
            let full = if template.probe == "manual" {
                command
            } else {
                let mut full = String::from("krafter red-team ");
                if template.mutating {
                    full.push_str("--mutating ");
                }
                full.push_str(&format!("--finding {} ", f.id));
                full.push_str(&command);
                full
            };
            Some(Step {
                id: f.id.clone(),
                class: f.rule.class,
                severity: f.rule.severity,
                file: f.path.clone(),
                line: f.line,
                probe: template.probe,
                command: full,
                mutating: template.mutating,
                consent: template.consent,
                missing,
                ledger: statuses
                    .get(&f.id)
                    .cloned()
                    .unwrap_or_else(|| "untested".into()),
            })
        })
        .collect();
    steps.sort_by(|a, b| {
        let rank = |s: &str| {
            SEVERITY_ORDER
                .iter()
                .position(|x| *x == s)
                .unwrap_or(UNRANKED)
        };
        rank(a.severity)
            .cmp(&rank(b.severity))
            .then(
                a.ledger
                    .starts_with("PROVEN")
                    .cmp(&b.ledger.starts_with("PROVEN")),
            )
            .then((a.file.as_str(), a.line).cmp(&(b.file.as_str(), b.line)))
    });
    steps
}
