//! Reflecting fixtures for the fuzz mutate-mode injector channels.
//! Every route echoes its channel input back into the body so the reflection
//! oracle fires; that lets a test assert detection AND a faithful repro.
use crate::common::{Request, Resp, serve};
use serde_json::Value;

pub fn start_fixture() -> u16 {
    serve(respond)
}

// `/reflect?q=` echoes the URL query (url channel); `/header` echoes the
// X-Probe header (header channel); `/echo` echoes the raw request body
// (body and multipart channels — multipart's framed part lands here verbatim).
fn respond(req: Request) -> Resp {
    let url = &req.url;
    let path = url.split('?').next().unwrap_or(url);
    let echoed = match path {
        "/reflect" => format!("query was: {}", query_value(url, "q")),
        "/header" => format!("header was: {}", req.header("x-probe").unwrap_or_default()),
        _ => String::from_utf8_lossy(&req.body).into_owned(),
    };
    Resp {
        code: 200,
        body: echoed,
        headers: vec![("Content-Type".into(), "text/plain".into())],
    }
}

fn query_value(url: &str, key: &str) -> String {
    url.split('?')
        .nth(1)
        .unwrap_or("")
        .split('&')
        .filter_map(|p| p.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_string())
        .unwrap_or_default()
}

// A reflecting fixture flags every channel; the test then asserts the emitted
// repro_curl / request faithfully reproduces what the channel actually sent.
pub fn run(cfg: &str, extra: &[&str]) -> Value {
    let mut args = vec!["fuzz", "--mutate", "--seed", "7", "--max-exec", "400"];
    args.extend_from_slice(extra);
    crate::common::run_red_team_mutating(cfg, &args)
}

pub fn anomalies(v: &Value) -> &Vec<Value> {
    v["anomalies"].as_array().expect("anomalies array")
}

pub fn first_repro(v: &Value) -> String {
    anomalies(v)[0]["repro_curl"]
        .as_str()
        .expect("repro_curl")
        .to_string()
}
