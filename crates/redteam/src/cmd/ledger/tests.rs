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

#[test]
fn the_gate_closes_only_on_the_class_probes_terminal_verdict() {
    use super::row::{BLOCKED, COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, NEEDS_DYNAMIC, PROVEN};
    // (class, status, mechanism, gate open)
    let cases = [
        ("jwt_no_verify", PROVEN, "jwt", true),
        ("jwt_no_verify", COULD_NOT_REPRODUCE, "jwt", true),
        ("jwt_no_verify", LIKELY, "jwt", false), // ceiling PROVEN: LIKELY is short
        ("jwt_no_verify", INCONCLUSIVE, "jwt", false),
        ("jwt_no_verify", NEEDS_DYNAMIC, "static", false),
        ("jwt_no_verify", PROVEN, "headers", false), // wrong probe
        ("enumeration", LIKELY, "timing", true),     // ceiling LIKELY
        ("enumeration", COULD_NOT_REPRODUCE, "timing", true),
        ("enumeration", INCONCLUSIVE, "timing", false),
        ("hardcoded_secret", PROVEN, "fuzz", false), // manual: no probe closes it
        ("hardcoded_secret", BLOCKED, "static", true),
        ("not_a_class", PROVEN, "fuzz", false),
    ];
    for (class, status, mechanism, open) in cases {
        let l = ledger(vec![row("r-1", class, "critical", status, mechanism)]);
        assert_eq!(
            super::evaluate(&l).ok,
            open,
            "{class} {status} by {mechanism}"
        );
    }
}

#[test]
fn a_weaker_run_does_not_replace_the_class_probes_verdict() {
    use super::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, keeps_evidence};
    let proven = row("r-1", "jwt_no_verify", "critical", PROVEN, "jwt");
    assert!(
        keeps_evidence(&proven, INCONCLUSIVE, "jwt"),
        "a down target erases nothing"
    );
    assert!(
        keeps_evidence(&proven, PROVEN, "headers"),
        "another probe is not the class's proof"
    );
    assert!(
        !keeps_evidence(&proven, COULD_NOT_REPRODUCE, "jwt"),
        "a verified fix is recorded"
    );
    let open = row(
        "r-2",
        "jwt_no_verify",
        "critical",
        "NEEDS-DYNAMIC",
        "static",
    );
    assert!(!keeps_evidence(&open, INCONCLUSIVE, "jwt"));
}

#[test]
fn add_refuses_a_class_the_gate_could_never_close() {
    let err = super::row::validate_add("misconfiguration", "high", None).unwrap_err();
    assert!(err.to_string().contains("jwt_no_verify"), "{err}");
    assert!(
        super::row::validate_add("JWT", "high", None).is_ok(),
        "aliases resolve"
    );
}
