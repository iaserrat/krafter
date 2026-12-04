use std::io::{Read, Write};
use std::net::TcpListener;

// A normal HTTP service: 200 + Server header + <title>. Returns its port.
pub fn http_service() -> u16 {
    crate::common::serve(|_| crate::common::Resp {
        code: 200,
        body: "<html><title>Live App</title></html>".into(),
        headers: vec![
            ("Content-Type".into(), "text/plain; charset=UTF-8".into()),
            ("Server".into(), "nginx/1.25".into()),
        ],
    })
}

// An open TCP port that speaks no HTTP: it accepts, reads, then closes without
// ever writing a valid status line. Recon must list it open, never as http.
pub fn raw_tcp() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for mut sock in listener.incoming().flatten() {
            let mut buf = [0u8; 64];
            let _ = sock.read(&mut buf);
            let _ = sock.write_all(b"GARBAGE-NOT-HTTP\r\n");
        }
    });
    port
}

// A live HTTP service whose body read fails: it sends a full status line +
// Server header (so send() succeeds and headers are in hand), promises a large
// body via Content-Length, sends a few bytes, then closes mid-body. The body
// read errors. Recon must still report status/server with an empty title.
pub fn truncated_body() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for mut sock in listener.incoming().flatten() {
            let mut buf = [0u8; 256];
            let _ = sock.read(&mut buf);
            let _ = sock.write_all(truncated_head().as_bytes());
            let _ = sock.flush();
            // drop(sock): close mid-body so the body read errors out.
        }
    });
    port
}

// Status line + headers promising 100000 bytes, followed by a tiny partial body.
fn truncated_head() -> String {
    "HTTP/1.1 200 OK\r\nServer: stall/1.0\r\nContent-Length: 100000\r\n\r\n<html>x".into()
}
