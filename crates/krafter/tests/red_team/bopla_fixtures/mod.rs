//! Resource-server fixture for the bopla mass-assignment oracle.
use crate::common::{Resp, serve};
use std::sync::atomic::{AtomicBool, Ordering};

// GET reads back is_admin reflecting committed state; the write echoes the body
// verbatim. `persist` commits on write; `preset` seeds the field before any write.
pub fn start_resource_server(persist: bool, preset: bool) -> u16 {
    let committed = AtomicBool::new(preset);
    serve(move |req| {
        let body = if req.method != "GET" {
            let buf = String::from_utf8_lossy(&req.body).into_owned();
            if persist && buf.contains("\"is_admin\":true") {
                committed.store(true, Ordering::SeqCst);
            }
            // Echo the submitted body verbatim (typical REST representation).
            buf
        } else if committed.load(Ordering::SeqCst) {
            r#"{"id":"1","is_admin":true}"#.into()
        } else {
            r#"{"id":"1","is_admin":false}"#.into()
        };
        Resp {
            code: 200,
            body,
            headers: vec![("Content-Type".into(), "application/json".into())],
        }
    })
}
