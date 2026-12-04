use crate::cmd::ledger::row::PROVEN;
use serde_json::json;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tiny_http::{Header, Request, Response, Server};

pub async fn run(args: Args) -> anyhow::Result<()> {
    tokio::task::spawn_blocking(move || serve(args)).await?
}

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 9099;
const DEFAULT_RESPONSE_BODY: &str = "rtk-callback ok";
const DEFAULT_RESPONSE_STATUS: u16 = 200;
const DEFAULT_MAX_BODY_BYTES: u64 = 8192;
const DEFAULT_CANARY: &str = "rtk-canary";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, default_value = DEFAULT_HOST)]
    pub host: String,
    #[arg(long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
    #[arg(long)]
    pub log_file: Option<PathBuf>,
    #[arg(long, default_value = DEFAULT_RESPONSE_BODY)]
    pub respond_body: String,
    #[arg(long, default_value_t = DEFAULT_RESPONSE_STATUS)]
    pub respond_status: u16,
    #[arg(long, default_value_t = DEFAULT_MAX_BODY_BYTES)]
    pub max_body: u64,
    /// Only a request carrying this token is recorded as proof (--finding). Point
    /// the target at e.g. http://host:port/rtk-canary so an unrelated hit is not proof.
    #[arg(long, default_value = DEFAULT_CANARY)]
    pub canary: String,
}

fn capture(request: &mut Request, max_body: u64) -> serde_json::Value {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let headers = headers(request);
    let host_header = header(request, "host");
    let url = split_url(request.url());
    let mut raw = Vec::new();
    let _ = request.as_reader().take(max_body).read_to_end(&mut raw);
    json!({
        "tool": "callback", "ts_ms": ts,
        "remote_addr": request.remote_addr().map(|a| a.to_string()),
        "method": request.method().as_str(), "path": url.path, "query": url.query,
        "host_header": host_header, "headers": headers,
        "body": String::from_utf8_lossy(&raw), "body_len": raw.len(),
    })
}

fn headers(request: &Request) -> Vec<serde_json::Value> {
    request
        .headers()
        .iter()
        .map(|h: &Header| json!({"name": h.field.as_str().as_str(), "value": h.value.as_str()}))
        .collect()
}

fn header(request: &Request, name: &str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_string())
}

struct UrlParts {
    path: String,
    query: Option<String>,
}

fn split_url(url: &str) -> UrlParts {
    url.split_once('?')
        .map(|(path, query)| UrlParts {
            path: path.to_string(),
            query: Some(query.to_string()),
        })
        .unwrap_or_else(|| UrlParts {
            path: url.to_string(),
            query: None,
        })
}

struct HitLog {
    file: Option<std::fs::File>,
}

impl HitLog {
    pub fn open(path: Option<&std::path::PathBuf>) -> anyhow::Result<Self> {
        let file = path
            .map(|p| {
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .map_err(|e| anyhow::anyhow!("open log file {}: {e}", p.display()))
            })
            .transpose()?;
        Ok(Self { file })
    }

    pub fn write(&mut self, line: &str) {
        if let Some(file) = self.file.as_mut()
            && let Err(e) = writeln!(file, "{line}")
        {
            eprintln!("krafter: warning: log write failed: {e}");
        }
    }
}

const WILDCARD_HOST: &str = "0.0.0.0";

/// A hit is proof only if the canary we planted is in its path or query: that ties
/// the callback to the injection, not to ambient traffic.
fn proves(event: &serde_json::Value, canary: &str) -> bool {
    let field = |k| event[k].as_str().unwrap_or_default().to_string();
    field("path").contains(canary) || field("query").contains(canary)
}

fn serve(args: Args) -> anyhow::Result<()> {
    let addr = format!("{}:{}", args.host, args.port);
    let server = Server::http(&addr).map_err(|e| anyhow::anyhow!("bind {addr}: {e}"))?;
    announce(&args, &addr);
    let mut log = HitLog::open(args.log_file.as_ref())?;
    for mut request in server.incoming_requests() {
        let mut event = capture(&mut request, args.max_body);
        // The target calling home is the proof for SSRF/XXE, but only when the
        // request carries our canary: the agent's own curl or a health check is not.
        if proves(&event, &args.canary) {
            event["status"] = serde_json::Value::from(PROVEN);
            crate::cmd::record(&event);
        }
        let line = event.to_string();
        println!("{line}");
        let _ = std::io::stdout().flush();
        log.write(&line);
        let status = tiny_http::StatusCode(args.respond_status);
        let response = Response::from_string(args.respond_body.clone()).with_status_code(status);
        let _ = request.respond(response);
    }
    Ok(())
}

fn announce(args: &Args, addr: &str) {
    eprintln!("krafter: callback server listening on http://{addr}/");
    eprintln!("krafter: point the target at e.g. http://{addr}/rtk-canary and watch stdout");
    if args.host == WILDCARD_HOST {
        eprintln!("krafter: warning: bound to 0.0.0.0 — reachable from other hosts on the network");
    }
    if let Some(file) = &args.log_file {
        eprintln!("krafter: logging hits to {}", file.display());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn only_a_hit_carrying_the_canary_is_proof() {
        let canary = "rtk-canary";
        assert!(super::proves(
            &json!({"path": "/rtk-canary", "query": null}),
            canary
        ));
        assert!(super::proves(
            &json!({"path": "/x", "query": "u=http://h/rtk-canary"}),
            canary
        ));
        // An unrelated request (health check, the agent's own probe) is not proof.
        assert!(!super::proves(
            &json!({"path": "/health", "query": null}),
            canary
        ));
        assert!(!super::proves(
            &json!({"path": "/", "query": "a=b"}),
            canary
        ));
    }
}
