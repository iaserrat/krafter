use super::*;

#[test]
fn probe_verdicts_map_to_ledger_status() {
    let cases = [
        (
            serde_json::json!({"verdict": "PROVEN IDOR: actor A and compare actor both read 5 private record(s)"}),
            row::PROVEN,
        ),
        (
            serde_json::json!({"verdict": "no race observed (1 succeeded, 1 distinct effect)"}),
            row::COULD_NOT_REPRODUCE,
        ),
        (
            serde_json::json!({"verdict": "JWT SAFE"}),
            row::COULD_NOT_REPRODUCE,
        ),
        (
            serde_json::json!({"verdict": "INCONCLUSIVE - 10 of 10 requests never completed"}),
            row::INCONCLUSIVE,
        ),
        (serde_json::json!({"signal": true}), row::PROVEN),
        (
            serde_json::json!({"signal": false}),
            row::COULD_NOT_REPRODUCE,
        ),
    ];
    for (doc, want) in cases {
        assert_eq!(row::status_from_document(&doc), want, "{doc}");
    }
}

#[test]
fn unproven_critical_finding_blocks_the_report() {
    let l = ledger(vec![row(
        "r-1",
        "idor",
        "critical",
        row::NEEDS_DYNAMIC,
        "static",
    )]);
    let v = check::evaluate(&l);
    assert!(!v.ok);
    assert_eq!(v.blocking.len(), 1);
    assert!(
        v.blocking[0]["why"]
            .as_str()
            .unwrap()
            .contains("NEEDS-DYNAMIC")
    );
}

#[test]
fn a_proven_finding_must_name_the_probe_its_class_requires() {
    let wrong = ledger(vec![row("r-1", "idor", "critical", row::PROVEN, "curl")]);
    assert!(!check::evaluate(&wrong).ok);
    let right = ledger(vec![row("r-1", "idor", "critical", row::PROVEN, "sweep")]);
    assert!(check::evaluate(&right).ok);
}

#[test]
fn a_named_blocker_releases_the_gate_and_invented_reasons_do_not() {
    let blocked = ledger(vec![row("r-1", "idor", "critical", row::BLOCKED, "static")]);
    assert!(check::evaluate(&blocked).ok);
    assert!(row::allowed_reason("no-local-instance").is_ok());
    assert!(row::allowed_reason("ran out of time").is_err());
}
