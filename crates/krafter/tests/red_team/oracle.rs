//! Every class probe, run as the real binary, must reach its ceiling on a
//! vulnerable fixture, clear a safe one, and report INCONCLUSIVE when unreachable.
mod bopla_fixtures;
mod common;
mod cors_fixtures;
#[allow(dead_code)]
mod discover_safe;
mod gql_fixtures;
mod matrix_fixtures;
mod oracle_fixtures;
mod race_fixtures;
mod redirect_fixtures;
mod sweep_safe;
mod timing_fixtures;

use redteam::cmd::attack::{MANUAL, TABLE};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;

/// A fixture and the probe arguments for it; `{BASE}` becomes the fixture's origin.
struct Case {
    start: fn() -> u16,
    args: String,
}

enum Drive {
    Http {
        vulnerable: Case,
        safe: Case,
        mutating: bool,
    },
    /// The callback listener: the target calls it, so there is no port to close.
    Listener,
}

struct Row {
    probe: &'static str,
    drive: Drive,
}

fn http(probe: &'static str, vulnerable: Case, safe: Case, mutating: bool) -> Row {
    Row {
        probe,
        drive: Drive::Http {
            vulnerable,
            safe,
            mutating,
        },
    }
}

const TIMING: &str = r#"--body {"user":"{VAR}"} --a-value alice --b-value zzzzz --samples 60"#;
const JWT: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxIn0.vQHMObu-fEQFGqp2gPMlOYIth7OV-7xhBaNacfhA74I";
const MATRIX: &str = "--methods GET,POST,PUT,PATCH,DELETE";

fn rows() -> Vec<Row> {
    use common::start_server as server;
    let case = |start, args: &str| Case {
        start,
        args: args.into(),
    };
    let jwt = |route| format!("jwt --token {JWT} --verify-url {route}");
    let timing = |route| format!("timing --url {route} {TIMING}");
    let matrix = |route| format!("matrix --url {route} {MATRIX}");
    vec![
        http(
            "sweep",
            case(server, "sweep --url /records/{id} --range 1-5 --compare b"),
            case(
                sweep_safe::start_fixture,
                "sweep --url /records/{id} --range 1-6 --compare b",
            ),
            false,
        ),
        http(
            "fuzz",
            case(
                server,
                "fuzz --url /calc?expr={FUZZ} --payloads ssti --match-substr 4011",
            ),
            case(
                server,
                "fuzz --url /secure?x={FUZZ} --payloads ssti --match-substr 4011",
            ),
            false,
        ),
        http(
            "redirect",
            case(
                redirect_fixtures::start_redirect_fixture,
                "redirect --url /vuln?next={FUZZ}",
            ),
            case(
                redirect_fixtures::start_redirect_fixture,
                "redirect --url /safe?next={FUZZ}",
            ),
            false,
        ),
        http(
            "jwt",
            case(server, &jwt("/jwt-weak")),
            case(server, &jwt("/jwt-strict")),
            false,
        ),
        Row {
            probe: "callback",
            drive: Drive::Listener,
        },
        http(
            "cors",
            case(server, "cors --url /cors --origin https://evil.com"),
            case(
                cors_fixtures::start_safe_cors_server,
                "cors --url / --preflight",
            ),
            false,
        ),
        http(
            "headers",
            case(server, "headers --url / --path /secure"),
            case(oracle_fixtures::start_constant, "headers --url /"),
            false,
        ),
        http(
            "bopla",
            case(
                || bopla_fixtures::start_resource_server(true, false),
                "bopla --url /records/1 --read-url /records/1 --field is_admin=true",
            ),
            case(
                || bopla_fixtures::start_resource_server(false, false),
                "bopla --url /records/1 --read-url /records/1 --field is_admin=true",
            ),
            true,
        ),
        http(
            "matrix",
            case(matrix_fixtures::start_fixture, &matrix("/gated/1")),
            case(matrix_fixtures::start_fixture, &matrix("/public/1")),
            true,
        ),
        http(
            "smuggle",
            case(oracle_fixtures::start_desync, "smuggle --url {BASE}/"),
            case(server, "smuggle --url {BASE}/"),
            true,
        ),
        http(
            "gql",
            case(
                gql_fixtures::start_fixture,
                "gql --url / --endpoint /vuln --introspection --batching",
            ),
            case(
                server,
                "gql --url / --endpoint /echo --introspection --batching --aliasing",
            ),
            false,
        ),
        http(
            "discover",
            case(server, "discover"),
            case(
                || discover_safe::spawn(discover_safe::spa_catch_all),
                "discover",
            ),
            false,
        ),
        http(
            "race",
            case(
                race_fixtures::start_fixture,
                "race --url /nolock --count 20",
            ),
            case(
                race_fixtures::start_fixture,
                "race --url /locked --count 20",
            ),
            true,
        ),
        http(
            "timing",
            case(timing_fixtures::start_fixture, &timing("/enum")),
            case(timing_fixtures::start_fixture, &timing("/login")),
            false,
        ),
    ]
}

fn ceiling(probe: &str) -> &'static str {
    TABLE
        .iter()
        .find(|c| c.probe == probe)
        .expect("probe in attack::TABLE")
        .ceiling
}

fn closed_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// The probe's result document, or why there is none.
fn run(port: u16, mutating: bool, args: &str) -> Result<Value, String> {
    let base = format!("http://127.0.0.1:{port}");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_krafter"));
    cmd.args(["red-team", "--config", &common::write_config(port)]);
    if mutating {
        cmd.arg("--mutating");
    }
    let out = cmd
        .args(args.replace("{BASE}", &base).split_whitespace())
        .output()
        .expect("run krafter red-team");
    let doc: Value = serde_json::from_slice(&out.stdout).map_err(|e| {
        format!(
            "no JSON ({e}), exit {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        )
    })?;
    Ok(doc)
}

#[test]
fn every_probe_reaches_its_ceiling_clears_safe_and_fails_closed() {
    let mut failures = Vec::new();
    for row in rows() {
        let Drive::Http {
            vulnerable,
            safe,
            mutating,
        } = row.drive
        else {
            continue;
        };
        let cells = [
            (
                "vulnerable",
                (vulnerable.start)(),
                &vulnerable.args,
                ceiling(row.probe),
            ),
            ("safe", (safe.start)(), &safe.args, "COULD-NOT-REPRODUCE"),
            (
                "closed port",
                closed_port(),
                &vulnerable.args,
                "INCONCLUSIVE",
            ),
        ];
        for (cell, port, args, want) in cells {
            match run(port, mutating, args) {
                Ok(doc) if doc["status"] == want => {}
                // timing refuses with no clean samples (no document, non-zero exit): fail-closed too.
                Err(_) if row.probe == "timing" && cell == "closed port" => {}
                got => failures.push(format!("{} {cell}: want {want}, got {got:?}", row.probe)),
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Send one request to the listener and wait for its answer, so hits log in order.
fn hit(port: u16, method: &str, path: &str, body: &str) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        s,
        "{method} {path} HTTP/1.1\r\nHost: target\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    s.read_to_string(&mut String::new()).unwrap();
}

// Only a call-home carrying the planted canary proves SSRF; ambient traffic does not.
#[test]
fn callback_proves_only_a_hit_carrying_the_canary() {
    let port = closed_port();
    let log = std::env::temp_dir().join(format!("rtk_oracle_cb_{port}.jsonl"));
    let _ = std::fs::remove_file(&log);
    let mut child = Command::new(env!("CARGO_BIN_EXE_krafter"))
        .args([
            "red-team",
            "callback",
            "--host",
            "127.0.0.1",
            "--canary",
            "oracle-canary",
        ])
        .args(["--port", &port.to_string(), "--log-file"])
        .arg(&log)
        .spawn()
        .expect("spawn callback");
    for _ in 0..200 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // Connections that never send a request must not delay a real hit.
    let _idle: Vec<TcpStream> = (0..8)
        .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
        .collect();
    hit(port, "GET", "/health", "");
    hit(port, "POST", "/x?u=http://h/oracle-canary", "leaked=1");
    child.kill().ok();
    child.wait().ok();
    let lines: Vec<Value> = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let _ = std::fs::remove_file(&log);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_ne!(lines[0]["status"], "PROVEN", "{}", lines[0]);
    assert_eq!(lines[1]["status"], ceiling("callback"), "{}", lines[1]);
    assert_eq!(lines[1]["body"], "leaked=1", "{}", lines[1]);
}

#[test]
fn every_class_probe_has_a_row() {
    let probes: std::collections::BTreeSet<&str> = TABLE
        .iter()
        .map(|c| c.probe)
        .filter(|p| *p != MANUAL)
        .collect();
    let rows: std::collections::BTreeSet<&str> = rows().iter().map(|r| r.probe).collect();
    assert_eq!(probes, rows);
}
