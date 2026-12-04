//! `krafter red-team scan` — code-level vulnerability patterns on the change,
//! with function-local reachability. No network, no guessing: a sink without a
//! reachable input is reported as nothing.

use crate::cmd;
use regex::Regex;
use rules::{Rule, Taint, lang_for};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub mod rules;
mod taint;

const SEVERITY_ORDER: &[&str] = &["critical", "high", "medium", "low"];

pub fn run(args: Args, ctx: &repo::Ctx) -> anyhow::Result<()> {
    let scope = &ctx.scope;
    let min_rank = rank(args.min_severity.as_deref().unwrap_or("low"));
    let classes: Option<Vec<String>> = args.class.as_ref().map(|raw| {
        raw.split(',')
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect()
    });
    let (findings, unmeasured) = collect(ctx, scope, min_rank, classes.as_deref())?;
    eprintln!(
        "krafter: scan: {} finding(s) in scope {}",
        findings.len(),
        scope.label()
    );
    emit(scope, &ctx.base, &findings, &unmeasured);
    Ok(())
}

fn line_of(text: &str, idx: usize) -> u32 {
    text.as_bytes()[..idx]
        .iter()
        .filter(|b| **b == b'\n')
        .count() as u32
        + 1
}

pub(crate) fn rank(severity: &str) -> usize {
    SEVERITY_ORDER
        .iter()
        .position(|s| s.eq_ignore_ascii_case(severity))
        .unwrap_or(SEVERITY_ORDER.len() - 1)
}

fn looks_like_code(path: &str) -> bool {
    crate::cmd::exts::UNSUPPORTED_CODE_EXTS
        .iter()
        .any(|ext| path.ends_with(&format!(".{ext}")))
}

#[derive(clap::Args)]
pub struct Args {
    /// Drop findings below this severity (critical|high|medium|low).
    #[arg(long)]
    pub min_severity: Option<String>,

    /// Scan only these classes (comma separated), e.g. sql_injection,ssrf.
    #[arg(long)]
    pub class: Option<String>,
}

// The change's scan without the printing: findings, ids, accepted flags.

/// The scanner's work without the printing: used by `run` and by `plan`.
pub(crate) fn collect(
    ctx: &repo::Ctx,
    scope: &repo::Scope,
    min_rank: usize,
    classes: Option<&[String]>,
) -> anyhow::Result<(Vec<Finding>, Vec<String>)> {
    let files = scope.changed_files(&ctx.repo, &ctx.base)?;
    let paths: Vec<String> = files
        .iter()
        .filter(|f| !f.new.is_empty())
        .map(|f| f.new.clone())
        .collect();
    let mut findings: Vec<Finding> = Vec::new();
    let mut unmeasured: Vec<String> = Vec::new();
    for path in &paths {
        if rules::is_test_path(path) || rules::is_generated_path(path) {
            continue;
        }
        let Some(lang) = lang_for(path) else {
            if looks_like_code(path) {
                unmeasured.push(path.clone());
            }
            continue;
        };
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(path)) else {
            unmeasured.push(path.clone());
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        findings.extend(scan_file(path, &text, lang, min_rank, classes));
    }
    findings.sort_by(|a, b| {
        (a.path.as_str(), a.line, a.rule.class).cmp(&(b.path.as_str(), b.line, b.rule.class))
    });
    let accepted = repo::accepted::ids(&ctx.repo);
    identify(&mut findings, &accepted);
    Ok((findings, unmeasured))
}

/// Assign ids in the file's own line order, so two sinks of one class in one
/// file stay distinct without a line number in the hash.
fn identify(findings: &mut [Finding], accepted: &std::collections::BTreeSet<String>) {
    let mut seen: std::collections::BTreeMap<(String, String), u32> = Default::default();
    for f in findings.iter_mut() {
        let symbol = f.symbol.clone();
        let n = seen
            .entry((f.rule.class.to_string(), symbol.clone()))
            .or_insert(0);
        f.id = repo::id::make('r', f.rule.class, &f.path, &symbol, *n);
        f.accepted = accepted.contains(&f.id);
        *n += 1;
    }
}

// One file through the rule table, with the taint check each rule asks for.

/// One file, no filtering: the unit the tests drive.
#[cfg(test)]
fn run_file(path: &str, text: &str) -> Vec<Finding> {
    match rules::lang_for(path) {
        Some(lang) => scan_file(path, text, lang, rank("low"), None),
        None => Vec::new(),
    }
}

fn scan_file(
    path: &str,
    text: &str,
    lang: &'static rules::Lang,
    min_rank: usize,
    classes: Option<&[String]>,
) -> Vec<Finding> {
    let file = taint::File::parse(path, text, lang);
    let imports_sql_client = Regex::new(rules::SQL_CLIENT_IMPORT)
        .expect("sql client pattern")
        .is_match(text);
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
        for caps in sink.captures_iter(text) {
            let m = caps.get(0).expect("group 0 is the whole match");
            let reads = caps.name(rules::READS).map(|a| a.as_str());
            let receiver = caps.name(rules::RECEIVER).map(|r| r.range());
            if receiver.is_some_and(|r| file.is_request_context(r))
                || (caps.name(rules::CLIENT).is_some() && !imports_sql_client)
            {
                continue;
            }
            let line = line_of(text, m.start());
            let statement = file.statement(m.start());
            if safe.as_ref().is_some_and(|safe| safe.is_match(statement)) {
                continue;
            }
            let flow = match rule.taint {
                Taint::None => Some(taint::Flow {
                    via: Vec::new(),
                    direct: true,
                }),
                Taint::Optional => Some(file.flow(m.start(), reads, safe.as_ref()).unwrap_or(
                    taint::Flow {
                        via: vec![
                            "no request input found in this function; confirm the entry point"
                                .into(),
                        ],
                        direct: false,
                    },
                )),
                Taint::Required => file.flow(m.start(), reads, safe.as_ref()),
            };
            let Some(flow) = flow else {
                continue;
            };
            let mut finding = finding(rule, path, line, statement, flow.via);
            finding.symbol = repo::id::enclosing(text, line).unwrap_or_default();
            out.push(finding);
        }
    }
    out.sort_by_key(|f| (f.line, f.rule.class));
    out.dedup_by(|a, b| a.line == b.line && a.rule.class == b.rule.class);
    out
}

// The scanner's document: one finding per reachable sink, with the CWE, the
// evidence, and the probe that can turn it into proof.

/// The probe that proves a class, from the one attack table; "manual" when none.
fn probe_for(class: &str) -> &'static str {
    crate::cmd::attack::lookup(class)
        .map(|c| c.probe)
        .unwrap_or(crate::cmd::attack::MANUAL)
}

const EVIDENCE_CHARS: usize = 160;

pub(crate) struct Finding {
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

fn finding(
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

fn emit(scope: &repo::Scope, base: &str, findings: &[Finding], unmeasured: &[String]) {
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
                "probe": probe_for(f.rule.class), "via": f.via, "accepted": f.accepted,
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

#[cfg(test)]
mod corpus_tests;
#[cfg(test)]
mod tests;
