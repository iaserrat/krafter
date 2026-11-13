//! Resource-server fixture for the bopla mass-assignment oracle.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tiny_http::{Header, Method, Response, Server};

// GET reads back is_admin reflecting committed state; the write echoes the body
// verbatim. `persist` commits on write; `preset` seeds the field before any write.
pub fn start_resource_server(persist: bool, preset: bool) -> u16 {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let port = server.server_addr().to_ip().expect("ip").port();
    let committed = Arc::new(AtomicBool::new(preset));
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let is_write = !matches!(req.method(), Method::Get);
            let body = if is_write {
                let mut buf = String::new();
                let _ = std::io::Read::read_to_string(req.as_reader(), &mut buf);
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
            let mut resp = Response::from_string(body).with_status_code(200);
            resp.add_header(
                Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap(),
            );
            let _ = req.respond(resp);
        }
    });
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::yield_now();
    }
    port
}
