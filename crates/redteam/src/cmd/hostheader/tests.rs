use super::prove::proves;
use crate::http;

fn outcome(status: u16, body: &str, location: Option<&str>) -> http::Outcome {
    http::Outcome {
        status,
        body_len: body.len(),
        body_raw: body.as_bytes().to_vec(),
        location: location.map(str::to_string),
        ..Default::default()
    }
}

#[test]
fn a_reflected_canary_proves_it() {
    let base = outcome(200, "welcome", None);
    assert_eq!(
        proves(&outcome(200, "reset: https://evil.example/x", None), &base),
        Some("body")
    );
    assert_eq!(
        proves(&outcome(302, "", Some("https://evil.example/x")), &base),
        Some("location")
    );
    // The baseline already mentions the canary: not attributable.
    let canary_base = outcome(200, "hello evil.example", None);
    assert!(proves(&outcome(200, "hello evil.example", None), &canary_base).is_none());
    assert!(proves(&outcome(200, "welcome", None), &base).is_none());
}
