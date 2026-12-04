use crate::cmd::ledger::row::PROVEN;
use serde_json::json;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

/// One parsed request: the request line, headers and up to `max_body` bytes of a
/// Content-Length body. A chunked body is not read; the hit itself is the proof.
struct Hit {
    method: String,
    url: String,
    headers: Vec<Header>,
    body: Vec<u8>,
}

struct Header {
    name: String,
    value: String,
}

const HEAD_END: &[u8] = b"\r\n\r\n";
const READ_CHUNK: usize = 4096;
const MAX_HEAD_BYTES: usize = 64 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(10);

fn read_hit(stream: &mut TcpStream, max_body: u64) -> Option<Hit> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; READ_CHUNK];
    let head_len = loop {
        if let Some(at) = buf.windows(HEAD_END.len()).position(|w| w == HEAD_END) {
            break at + HEAD_END.len();
        }
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return None,
            Ok(n) if buf.len() + n <= MAX_HEAD_BYTES => buf.extend_from_slice(&chunk[..n]),
            Ok(_) => return None,
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_len]).into_owned();
    let mut lines = head.split("\r\n");
    let mut request_line = lines.next()?.split(' ');
    let method = request_line.next()?.to_string();
    let url = request_line.next()?.to_string();
    let headers: Vec<Header> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| Header {
            name: name.trim().to_string(),
            value: value.trim().to_string(),
        })
        .collect();
    let find = |name: &str| {
        headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case(name))
            .map(|h| h.value.clone())
    };
    if find("expect").is_some_and(|v| v.eq_ignore_ascii_case("100-continue")) {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    let declared: u64 = find("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = buf.split_off(head_len);
    let want = usize::try_from(declared.min(max_body)).unwrap_or(usize::MAX);
    if body.len() < want {
        let _ = stream
            .take((want - body.len()) as u64)
            .read_to_end(&mut body);
    }
    body.truncate(want);
    Some(Hit {
        method,
        url,
        headers,
        body,
    })
}

fn capture(hit: &Hit, remote: Option<SocketAddr>) -> serde_json::Value {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let headers: Vec<_> = hit
        .headers
        .iter()
        .map(|h| json!({"name": h.name, "value": h.value}))
        .collect();
    let host_header = hit
        .headers
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case("host"))
        .map(|h| h.value.clone());
    let url = split_url(&hit.url);
    json!({
        "tool": "callback", "ts_ms": ts,
        "remote_addr": remote.map(|a| a.to_string()),
        "method": hit.method, "path": url.path, "query": url.query,
        "host_header": host_header, "headers": headers,
        "body": String::from_utf8_lossy(&hit.body), "body_len": hit.body.len(),
    })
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

// One thread per connection and one request per connection: a slow or idle
// client never delays another hit.
fn serve(args: Args) -> anyhow::Result<()> {
    let addr = format!("{}:{}", args.host, args.port);
    let listener = TcpListener::bind(&addr).map_err(|e| anyhow::anyhow!("bind {addr}: {e}"))?;
    announce(&args, &addr);
    let log = Arc::new(Mutex::new(HitLog::open(args.log_file.as_ref())?));
    let args = Arc::new(args);
    for stream in listener.incoming().flatten() {
        let (args, log) = (Arc::clone(&args), Arc::clone(&log));
        std::thread::spawn(move || handle(stream, &args, &log));
    }
    Ok(())
}

fn handle(mut stream: TcpStream, args: &Args, log: &Mutex<HitLog>) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let Some(hit) = read_hit(&mut stream, args.max_body) else {
        return;
    };
    let mut event = capture(&hit, stream.peer_addr().ok());
    // The target calling home is the proof for SSRF/XXE, but only when the
    // request carries our canary: the agent's own curl or a health check is not.
    if proves(&event, &args.canary) {
        event["status"] = serde_json::Value::from(PROVEN);
        crate::cmd::record(&event);
    }
    let line = event.to_string();
    {
        let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
        println!("{line}");
        let _ = std::io::stdout().flush();
        log.write(&line);
    }
    let response = format!(
        "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        args.respond_status,
        reason(args.respond_status),
        args.respond_body.len(),
        args.respond_body
    );
    let _ = stream.write_all(response.as_bytes());
}

fn reason(status: u16) -> &'static str {
    reqwest::StatusCode::from_u16(status)
        .ok()
        .and_then(|s| s.canonical_reason())
        .unwrap_or("Unknown")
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
