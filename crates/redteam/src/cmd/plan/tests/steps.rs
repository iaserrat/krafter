use super::{finding, no_routes, rule};
use crate::cmd::plan::build;
use std::collections::BTreeMap;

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
