//! Std-only HTTP/1.1 fixture server: one thread and one request per connection.
//! Replaces tiny_http, whose task pool loses wakeups and stalls new connections.
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    }
}

pub struct Resp {
    pub code: u16,
    pub body: String,
    pub headers: Vec<(String, String)>,
}

/// Binds 127.0.0.1:0 and returns the port; the listener accepts from then on.
pub fn serve(handler: impl Fn(Request) -> Resp + Send + Sync + 'static) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    let port = listener.local_addr().expect("local addr").port();
    let handler = Arc::new(handler);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let handler = Arc::clone(&handler);
            std::thread::spawn(move || serve_one(stream, &*handler));
        }
    });
    port
}

fn serve_one(mut stream: TcpStream, handler: &dyn Fn(Request) -> Resp) {
    let Some(req) = read_request(&mut stream) else {
        return;
    };
    let r = handler(req);
    let mut out = format!("HTTP/1.1 {} \r\n", r.code);
    for (k, v) in &r.headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    let len = r.body.len();
    out.push_str(&format!(
        "Content-Length: {len}\r\nConnection: close\r\n\r\n"
    ));
    out.push_str(&r.body);
    let _ = stream.write_all(out.as_bytes());
    // Drain unread bytes (e.g. a smuggled tail) so close sends FIN, not RST.
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let _ = std::io::copy(&mut stream, &mut std::io::sink());
}

// Reads the head, then exactly Content-Length body bytes (absent means none).
fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let head_end = loop {
        if let Some(i) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return None,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
        }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut start = lines.next()?.split(' ');
    let method = start.next()?.to_string();
    let url = start.next()?.to_string();
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect();
    let mut req = Request {
        method,
        url,
        headers,
        body: raw.split_off(head_end + 4),
    };
    let len: usize = req
        .header("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    while req.body.len() < len {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => return None,
            Ok(n) => req.body.extend_from_slice(&buf[..n]),
        }
    }
    req.body.truncate(len);
    Some(req)
}

pub fn start_server() -> u16 {
    serve(|req| {
        super::routes::handle(
            &req.method,
            &req.url,
            req.header("origin"),
            req.header("x-user"),
            req.header("authorization"),
        )
    })
}
