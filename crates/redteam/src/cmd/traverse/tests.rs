use super::prove::proves;
use crate::http;

fn body(status: u16, text: &str) -> http::Outcome {
    http::Outcome {
        status,
        body_len: text.len(),
        body_raw: text.as_bytes().to_vec(),
        ..Default::default()
    }
}

#[test]
fn file_content_proves_it_status_does_not() {
    let base = body(200, "public file");
    assert!(proves(&body(200, "root:x:0:0:root:/root:/bin/bash"), &base, None).is_some());
    // The baseline already carries the marker: not attributable to the payload.
    assert!(proves(&body(200, "root:x:0:0"), &body(200, "root:x:0:0"), None).is_none());
    // A 200 with the ordinary body proves nothing.
    assert!(proves(&body(200, "public file"), &base, None).is_none());
    // A denied response proves nothing even if a marker leaks in an error page.
    assert!(proves(&body(403, "root:x:0:0"), &base, None).is_none());
    // The operator can name their own marker.
    assert!(proves(&body(200, "rtk-marker here"), &base, Some("rtk-marker")).is_some());
}
