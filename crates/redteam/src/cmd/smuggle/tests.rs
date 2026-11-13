use super::probe;
use super::raw::RawOutcome;
use super::report::classify;
use super::response::parse_status;

#[test]
fn parse_status_tolerates_version_and_spacing() {
    assert_eq!(parse_status(b"HTTP/1.1 200 OK\r\n"), 200);
    assert_eq!(parse_status(b"HTTP/1.0 404 Not Found\r\n"), 404);
    // Fixed-offset parsing broke on these: shorter version / extra space.
    assert_eq!(parse_status(b"HTTP/2 503 Unavailable\r\n"), 503);
    assert_eq!(parse_status(b"HTTP/1.1  301 Moved\r\n"), 301);
    assert_eq!(parse_status(b"garbage"), 0);
}

fn outcome(status: u16, body: &str) -> RawOutcome {
    RawOutcome {
        status,
        body_raw: body.as_bytes().to_vec(),
        error: None,
    }
}

#[test]
fn classify_flags_only_canary_reflection_not_status_flip() {
    let t = probe::all_techniques("h:80", "/", "POST", "/c", &[])
        .pop()
        .unwrap();
    // Follow-up status differs from a 200 baseline but no canary: must be SAFE.
    let flip = classify(&outcome(400, "x"), &outcome(503, "overloaded"), &t, "/c");
    assert_eq!(flip.verdict, "SAFE", "bare status flip must not be flagged");
    // Smuggled canary surfaced in the follow-up body: the one sound signal.
    let hit = classify(
        &outcome(400, "x"),
        &outcome(200, "served /c here"),
        &t,
        "/c",
    );
    assert_eq!(hit.verdict, "EXPLOITABLE");
}
