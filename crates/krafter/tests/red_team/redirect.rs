mod common;

use tiny_http::{Header, Response, Server, StatusCode};

fn start_redirect_fixture() -> u16 {
    let server = Server::http("127.0.0.1:0").expect("bind ephemeral");
    let port = server.server_addr().to_ip().expect("ip").port();
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            let url = req.url().to_string();
            let next = url
                .split('?')
                .nth(1)
                .and_then(|q| q.split('&').find_map(|p| p.strip_prefix("next=")))
                .map(|v| v.to_string())
                .unwrap_or_default();
            let (status, location): (u16, String) = if url.starts_with("/vuln") {
                (302, next)
            } else {
                (302, "/home".to_string())
            };
            let loc = Header::from_bytes(&b"Location"[..], location.as_bytes()).unwrap();
            let _ = req.respond(Response::empty(StatusCode(status)).with_header(loc));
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

#[test]
fn flags_an_open_redirect() {
    let port = start_redirect_fixture();
    let cfg = common::write_config(port);
    let v = common::run_red_team(&cfg, &["redirect", "--url", "/vuln?next={FUZZ}"]);
    assert_eq!(v["verdict"], "OPEN REDIRECT", "{v:#}");
    let findings = v["findings"].as_array().unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f["location"].as_str().unwrap().contains("evil.example")),
        "{v:#}"
    );
}

#[test]
fn clears_a_relative_redirect() {
    let port = start_redirect_fixture();
    let cfg = common::write_config(port);
    let v = common::run_red_team(&cfg, &["redirect", "--url", "/safe?next={FUZZ}"]);
    assert_eq!(v["verdict"], "NO OPEN REDIRECT", "{v:#}");
    assert!(v["findings"].as_array().unwrap().is_empty(), "{v:#}");
}
