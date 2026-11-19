use super::prove::proves;
use crate::http;

fn outcome(status: u16, location: Option<&str>) -> http::Outcome {
    http::Outcome {
        status,
        location: location.map(str::to_string),
        ..Default::default()
    }
}

#[test]
fn only_a_canary_host_in_location_proves_it() {
    let base = outcome(302, Some("/home"));
    assert!(
        proves(
            &outcome(302, Some("https://evil.example/rtk-redirect")),
            &base
        )
        .is_some()
    );
    assert!(proves(&outcome(302, Some("//evil.example/rtk-redirect")), &base).is_some());
    // A redirect to a relative path is not an open redirect.
    assert!(proves(&outcome(302, Some("/dashboard")), &base).is_none());
    // A 200 with a body is not a redirect.
    assert!(proves(&outcome(200, None), &base).is_none());
    // A baseline that already redirects to the canary is not our finding.
    let canary_base = outcome(302, Some("https://evil.example/rtk-redirect"));
    assert!(
        proves(
            &outcome(302, Some("https://evil.example/rtk-redirect")),
            &canary_base
        )
        .is_none()
    );
}
