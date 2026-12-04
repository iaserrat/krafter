use tiny_http::{Header, Response, Server};

pub(super) struct Resp {
    pub(super) code: u16,
    pub(super) body: String,
    pub(super) headers: Vec<(String, String)>,
}

pub fn start_server() -> u16 {
    let server = Server::http("127.0.0.1:0").expect("bind ephemeral");
    let port = server.server_addr().to_ip().expect("ip addr").port();
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            let r = super::routes::handle(
                req.method().as_str(),
                req.url(),
                header_val(&req, "origin"),
                header_val(&req, "x-user"),
                header_val(&req, "authorization"),
            );
            let mut resp = Response::from_string(r.body).with_status_code(r.code);
            for (k, v) in &r.headers {
                resp.add_header(Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap());
            }
            let _ = req.respond(resp);
        }
    });
    wait_until_ready(port);
    port
}

fn wait_until_ready(port: u16) {
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::yield_now();
    }
}

fn header_val(req: &tiny_http::Request, name: &str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}
