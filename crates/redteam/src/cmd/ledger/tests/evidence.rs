use super::*;

#[test]
fn scanner_classes_name_the_probe_that_can_confirm_them() {
    let pairs = [
        ("sql_injection", "fuzz"),
        ("path_traversal", "traverse"),
        ("open_redirect", "redirect"),
        ("ssti", "ssti"),
        ("ssrf", "callback"),
        ("jwt_no_verify", "jwt"),
        ("hostheader", "hostheader"),
    ];
    for (class, probe) in pairs {
        assert_eq!(row::required_probe(class), Some(probe), "{class}");
    }
    assert_eq!(row::required_probe("unknown_class"), None);
}

#[test]
fn classifying_keeps_probe_evidence() {
    let mut proven = row("r-1", "idor", "high", row::PROVEN, "sweep");
    row::classify(&mut proven, "idor".into(), "high".into(), None);
    assert_eq!(proven.status, row::PROVEN);

    let mut fresh = Ledger::default().upsert("r-2").clone();
    row::classify(&mut fresh, "idor".into(), "high".into(), None);
    assert_eq!(fresh.status, row::NEEDS_DYNAMIC);

    let mut forced = row("r-3", "idor", "high", row::PROVEN, "sweep");
    row::classify(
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
        row::NEEDS_DYNAMIC,
        "static",
    )]);
    assert!(check::evaluate(&l).ok);
}
