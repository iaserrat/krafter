//! Raw-TCP fixtures for oracle cells tiny_http cannot serve: it always adds a
//! `Server` header, drops a connection under a 20-way race, and never desyncs.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Mutex;

/// One response for every request: every security header, a fully flagged cookie,
/// no `Server`. headers must clear it; race sees a single effect.
pub fn start_constant() -> u16 {
    spawn(|_, _| {
        "HTTP/1.1 200 OK\r\nStrict-Transport-Security: max-age=63072000\r\n\
         Content-Security-Policy: default-src 'self'\r\nX-Content-Type-Options: nosniff\r\n\
         Set-Cookie: sid=abc; Secure; HttpOnly; SameSite=Lax\r\n\
         Content-Length: 2\r\nConnection: close\r\n\r\nok"
            .to_string()
    })
}

/// A TE back end: bytes after the 0-chunk are queued as the next request, so
/// the following connection is answered for the smuggled path.
pub fn start_desync() -> u16 {
    spawn(|req, queued| {
        let mut queued = queued.lock().unwrap();
        if let Some((_, rest)) = req.split_once("\r\n\r\n0\r\n\r\n") {
            *queued = rest
                .strip_prefix("GET ")
                .and_then(|r| r.split(' ').next())
                .map(String::from);
            return reply("ok");
        }
        match queued.take() {
            Some(path) => reply(&format!("no route {path}")),
            None => reply("ok"),
        }
    })
}

fn reply(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn spawn(handler: fn(&str, &Mutex<Option<String>>) -> String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let queued = Mutex::new(None);
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let resp = handler(&String::from_utf8_lossy(&buf[..n]), &queued);
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    port
}
