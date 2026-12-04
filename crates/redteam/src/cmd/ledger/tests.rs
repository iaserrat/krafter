//! Ledger rows, gates and block reasons.
use super::Ledger;
use super::row::Row;

fn row(id: &str, class: &str, severity: &str, status: &str, mechanism: &str) -> Row {
    let mut r = Ledger::default().upsert(id).clone();
    r.class = Some(class.into());
    r.severity = Some(severity.into());
    r.status = status.into();
    r.mechanism = mechanism.into();
    r
}

fn ledger(rows: Vec<Row>) -> Ledger {
    Ledger { rows }
}

#[test]
fn scanner_classes_name_the_probe_that_can_confirm_them() {
    let pairs = [
        ("sql_injection", "fuzz"),
        ("path_traversal", "fuzz"),
        ("open_redirect", "redirect"),
        ("ssti", "fuzz"),
        ("ssrf", "callback"),
        ("jwt_no_verify", "jwt"),
    ];
    for (class, probe) in pairs {
        assert_eq!(super::row::required_probe(class), Some(probe), "{class}");
    }
    assert_eq!(super::row::required_probe("unknown_class"), None);
    assert_eq!(super::row::required_probe("hostheader"), None);
    assert!(super::row::manual("hostheader").is_some());
}

#[test]
fn classifying_keeps_probe_evidence() {
    let mut proven = row("r-1", "idor", "high", super::row::PROVEN, "sweep");
    super::row::classify(&mut proven, "idor".into(), "high".into(), None);
    assert_eq!(proven.status, super::row::PROVEN);

    let mut fresh = Ledger::default().upsert("r-2").clone();
    super::row::classify(&mut fresh, "idor".into(), "high".into(), None);
    assert_eq!(fresh.status, super::row::NEEDS_DYNAMIC);

    let mut forced = row("r-3", "idor", "high", super::row::PROVEN, "sweep");
    super::row::classify(
        &mut forced,
        "idor".into(),
        "high".into(),
        Some("LIKELY".into()),
    );
    assert_eq!(forced.status, "LIKELY");
}

#[test]
fn medium_findings_do_not_gate() {
    let l = ledger(vec![row(
        "r-1",
        "headers",
        "medium",
        super::row::NEEDS_DYNAMIC,
        "static",
    )]);
    assert!(super::evaluate(&l).ok);
}

#[test]
fn ledger_reads_the_probe_status_and_fails_closed() {
    let cases = [
        (
            serde_json::json!({"status": "PROVEN", "verdict": "x"}),
            super::row::PROVEN,
        ),
        (serde_json::json!({"status": "LIKELY"}), super::row::LIKELY),
        (
            serde_json::json!({"status": "COULD-NOT-REPRODUCE"}),
            super::row::COULD_NOT_REPRODUCE,
        ),
        // Prose is never parsed: a "proven"-sounding verdict without a status is not proof.
        (
            serde_json::json!({"verdict": "PROVEN IDOR: both read 5 records"}),
            super::row::INCONCLUSIVE,
        ),
        (
            serde_json::json!({"status": "BLOCKED"}),
            super::row::INCONCLUSIVE,
        ),
        (
            serde_json::json!({"status": "proven"}),
            super::row::INCONCLUSIVE,
        ),
    ];
    for (doc, want) in cases {
        assert_eq!(super::row::status_from_document(&doc), want, "{doc}");
    }
}

#[test]
fn unproven_critical_finding_blocks_the_report() {
    let l = ledger(vec![row(
        "r-1",
        "idor",
        "critical",
        super::row::NEEDS_DYNAMIC,
        "static",
    )]);
    let v = super::evaluate(&l);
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
    let wrong = ledger(vec![row(
        "r-1",
        "idor",
        "critical",
        super::row::PROVEN,
        "curl",
    )]);
    assert!(!super::evaluate(&wrong).ok);
    let right = ledger(vec![row(
        "r-1",
        "idor",
        "critical",
        super::row::PROVEN,
        "sweep",
    )]);
    assert!(super::evaluate(&right).ok);
}

#[test]
fn a_named_blocker_releases_the_gate_and_invented_reasons_do_not() {
    let blocked = ledger(vec![row(
        "r-1",
        "idor",
        "critical",
        super::row::BLOCKED,
        "static",
    )]);
    assert!(super::evaluate(&blocked).ok);
    assert!(super::row::allowed_reason("no-local-instance").is_ok());
    assert!(super::row::allowed_reason("ran out of time").is_err());
}
