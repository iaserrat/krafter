//! The work queue's ordering, commands and placeholders.

use super::Step;
use crate::cmd::plan::build;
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

pub(super) fn no_routes() -> crate::cmd::plan::Routes {
    BTreeMap::new()
}

pub(super) fn commands(steps: &[Step]) -> Vec<String> {
    steps.iter().map(|s| s.command.clone()).collect()
}

#[test]
fn a_route_from_triage_fills_the_route_but_not_the_parameter() {
    let r = rule("sql_injection", "critical", "fuzz");
    let mut routes = crate::cmd::plan::Routes::new();
    routes.insert(
        "src/routes.js".to_string(),
        vec![crate::cmd::plan::Route {
            line: 5,
            path: "/records".to_string(),
        }],
    );
    let steps = build(
        &[finding("r-1", r, "src/routes.js", 7)],
        &routes,
        &BTreeMap::new(),
        Some("http://x"),
        true,
    );
    assert!(
        steps[0].command.contains("/records"),
        "{:?}",
        commands(&steps)
    );
    assert!(!steps[0].missing.contains(&"route"));
    assert!(steps[0].missing.contains(&"route_param"));
}

#[test]
fn without_a_target_every_step_says_what_it_is_missing() {
    let r = rule("sql_injection", "critical", "fuzz");
    let steps = build(
        &[finding("r-1", r, "src/a.js", 1)],
        &no_routes(),
        &BTreeMap::new(),
        None,
        false,
    );
    assert!(steps[0].missing.contains(&"base_url"));
    assert!(steps[0].command.contains("$BASE_URL"));

    // A cross-user probe cannot run without a second identity.
    let idor = rule("idor", "critical", "sweep");
    let steps = build(
        &[finding("r-2", idor, "src/a.js", 1)],
        &no_routes(),
        &BTreeMap::new(),
        Some("http://x"),
        false,
    );
    assert!(
        steps[0].missing.contains(&"identity_b"),
        "{:?}",
        steps[0].missing
    );
}

#[test]
fn every_scanner_class_has_a_template_or_is_unknown() {
    let known = [
        "sql_injection",
        "command_injection",
        "code_injection",
        "deserialization",
        "ssti",
        "path_traversal",
        "ssrf",
        "open_redirect",
        "nosql_injection",
        "mass_assignment",
        "prototype_pollution",
        "jwt_no_verify",
        "tls_no_verify",
        "weak_crypto",
        "insecure_random",
        "cors_misconfig",
        "debug_enabled",
        "hardcoded_secret",
        "ldap_injection",
        "xpath_injection",
        "redos",
        "insecure_cookie",
        "header_injection",
        "weak_tls",
        "xxe",
        "host_header",
    ];
    for class in known {
        assert!(
            crate::cmd::plan::steps::template(class).is_some(),
            "{class} has no plan template"
        );
    }
}

#[test]
fn a_step_carries_the_probe_and_the_finding_id() {
    let r = rule("sql_injection", "critical", "fuzz");
    let steps = build(
        &[finding("r-abc123def0", r, "src/routes.js", 7)],
        &no_routes(),
        &BTreeMap::new(),
        Some("http://127.0.0.1:8731"),
        true,
    );
    assert_eq!(steps.len(), 1);
    let cmd = &steps[0].command;
    assert!(
        cmd.starts_with("krafter red-team --finding r-abc123def0 fuzz"),
        "{cmd}"
    );
    assert!(cmd.contains("http://127.0.0.1:8731"), "{cmd}");
    assert_eq!(steps[0].ledger, "untested");
    // The parameter name is not knowable from the sink: it stays a placeholder.
    assert!(
        steps[0].missing.contains(&"route_param"),
        "{:?}",
        steps[0].missing
    );
}

#[test]
fn a_mutating_probe_is_flagged_and_never_hidden() {
    let r = rule("mass_assignment", "high", "bopla");
    let steps = build(
        &[finding("r-1", r, "src/a.js", 3)],
        &no_routes(),
        &BTreeMap::new(),
        Some("http://x"),
        true,
    );
    assert!(steps[0].mutating && steps[0].consent);
    assert!(steps[0].command.contains("--mutating"));
    assert!(!steps[0].command.contains("needs_mutating"));
}

#[test]
fn ordering_puts_critical_unproven_first() {
    let critical = rule("sql_injection", "critical", "fuzz");
    let high = rule("ssrf", "high", "callback");
    let mut statuses = BTreeMap::new();
    statuses.insert("r-hi".to_string(), "PROVEN".to_string());
    let steps = build(
        &[
            finding("r-hi", high, "src/a.js", 10),
            finding("r-cr", critical, "src/b.js", 20),
        ],
        &no_routes(),
        &statuses,
        Some("http://x"),
        true,
    );
    assert_eq!(steps[0].id, "r-cr");
    assert_eq!(steps[1].ledger, "PROVEN");
}
