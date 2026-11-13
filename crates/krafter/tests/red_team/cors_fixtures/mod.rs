//! Safe CORS fixture: the cors oracle's negative control.
use tiny_http::{Header, Response, Server};

// Safe own-origin allowlist: always answers with its OWN origin + credentials,
// never reflects the probe origin (evil/null/subdomain). Must be CLEARED.
pub fn start_safe_cors_server() -> u16 {
    let server = Server::http("127.0.0.1:0").expect("bind");
    let port = server.server_addr().to_ip().expect("ip").port();
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            let code = if req.method().as_str() == "OPTIONS" {
                204
            } else {
                200
            };
            let mut resp = Response::from_string("").with_status_code(code);
            for (k, v) in [
                ("Access-Control-Allow-Origin", "https://app.example.com"),
                ("Access-Control-Allow-Credentials", "true"),
                ("Access-Control-Allow-Methods", "GET, POST"),
            ] {
                resp.add_header(Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap());
            }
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
