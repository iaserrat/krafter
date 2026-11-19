//! The scanner's document: one finding per reachable sink, with the CWE, the
//! evidence, and the probe that can turn it into proof.

use super::rules::{self, Rule};
use crate::cmd;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const EVIDENCE_CHARS: usize = 160;

pub struct Finding {
    /// Stable finding id: class, path, enclosing symbol, occurrence.
    pub id: String,
    pub accepted: bool,
    pub rule: &'static Rule,
    /// Enclosing definition at the hit, or "" when the file has none above it.
    pub symbol: String,
    pub path: String,
    pub line: u32,
    pub evidence: String,
    pub confidence: &'static str,
    pub via: Vec<String>,
}

pub fn finding(
    rule: &'static Rule,
    path: &str,
    line: u32,
    statement: &str,
    via: Vec<String>,
) -> Finding {
    let evidence: String = statement.split_whitespace().collect::<Vec<_>>().join(" ");
    let evidence: String = evidence.chars().take(EVIDENCE_CHARS).collect();
    Finding {
        id: String::new(),
        accepted: false,
        symbol: String::new(),
        rule,
        path: path.to_string(),
        line,
        evidence,
        confidence: if via.is_empty() { "high" } else { "medium" },
        via,
    }
}

pub fn emit(scope: &repo::Scope, base: &str, findings: &[Finding], unmeasured: &[String]) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in findings {
        *counts.entry(finding.rule.severity).or_default() += 1;
    }
    let classes: BTreeSet<&str> = findings.iter().map(|f| f.rule.class).collect();
    let rows: Vec<serde_json::Value> = findings
        .iter()
        .map(|f| {
            json!({
                "id": f.id, "class": f.rule.class, "cwe": f.rule.cwe,
                "severity": f.rule.severity, "confidence": f.confidence,
                "path": f.path, "line": f.line, "evidence": f.evidence,
                "why": rules::describe(f.rule.class),
                "probe": f.rule.probe, "via": f.via, "accepted": f.accepted,
            })
        })
        .collect();
    cmd::emit(&json!({
        "tool": "scan",
        "scope": {"mode": scope.label(), "base": base},
        "counts": counts,
        "classes": classes,
        "findings": rows,
        "unmeasured": unmeasured,
        "note": "static finding, not proof: confirm with the named probe, then record it in the ledger",
    }));
}
