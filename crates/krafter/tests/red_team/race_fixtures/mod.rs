//! Raw-TCP fixtures for the race oracle's negative control. tiny_http drops one
//! of 20 simultaneous requests in ~30% of runs, so this serves one thread per connection.
//! `/locked` is idempotent: every concurrent winner gets the SAME 200 body
//! (one real effect). `/nolock` double-spends: each winner gets a DISTINCT body.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

pub fn start_fixture() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    let port = listener.local_addr().unwrap().port();
    let counter = Arc::new(AtomicU32::new(0));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let counter = Arc::clone(&counter);
            std::thread::spawn(move || serve(stream, &counter));
        }
    });
    port
}

fn serve(mut stream: TcpStream, counter: &AtomicU32) {
    let mut req = Vec::new();
    let mut buf = [0u8; 4096];
    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => req.extend_from_slice(&buf[..n]),
        }
    }
    let body = route(&String::from_utf8_lossy(&req), counter);
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

// Both paths answer 200 to every attempt, so a success-count oracle trips both.
// The effect (body) is what distinguishes a locked endpoint from a double-spend.
fn route(req: &str, counter: &AtomicU32) -> String {
    let url = req.split(' ').nth(1).unwrap_or("");
    let path = url.split('?').next().unwrap_or(url);
    match path {
        "/locked" => r#"{"redeemed":true,"order":"ORD-1"}"#.into(),
        "/nolock" => {
            let n = counter.fetch_add(1, Ordering::SeqCst);
            format!(r#"{{"redeemed":true,"order":"ORD-{n}"}}"#)
        }
        _ => r#"{"error":"not found"}"#.into(),
    }
}
