use crate::util;
use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, LOCATION, SERVER};
use reqwest::{Client, Method, RequestBuilder};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::{Duration, Instant};
use url::Url;

#[derive(Clone)]
pub struct HttpOpts {
    pub timeout: Duration,
    pub insecure_tls: bool,
    pub proxy: Option<String>,
    pub user_agent: String,
    pub headers: BTreeMap<String, String>,
}

pub fn build_client(opts: &HttpOpts) -> anyhow::Result<Client> {
    let mut builder = Client::builder()
        .timeout(opts.timeout)
        .default_headers(default_headers(&opts.headers))
        .user_agent(opts.user_agent.clone())
        .danger_accept_invalid_certs(opts.insecure_tls)
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::none());
    if let Some(proxy) = &opts.proxy
        && !proxy.is_empty()
    {
        builder = builder.proxy(reqwest::Proxy::all(proxy)?);
    }
    Ok(builder.build()?)
}

fn default_headers(headers: &BTreeMap<String, String>) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (key, value) in headers {
        match (
            HeaderName::from_bytes(key.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            (Ok(name), Ok(value)) => {
                map.insert(name, value);
            }
            _ => eprintln!("krafter: warning: skipping invalid default header '{key}'"),
        }
    }
    map
}

pub fn guard_target(
    target: &str,
    allow_remote: bool,
    allow_hosts: &[String],
) -> anyhow::Result<()> {
    let url = Url::parse(target).map_err(|e| anyhow::anyhow!("bad url '{target}': {e}"))?;
    let host = url.host_str().unwrap_or("");
    if is_local(host) || allow_hosts.iter().any(|h| h == host) {
        return Ok(());
    }
    if allow_remote {
        eprintln!("krafter: warning: targeting non-local host '{host}' (--allow-remote)");
        return Ok(());
    }
    anyhow::bail!(
        "refusing non-local target '{host}'. Add safety.allow_hosts or pass --allow-remote with authorization."
    )
}

fn is_local(host: &str) -> bool {
    let bare = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    match bare.parse::<std::net::IpAddr>() {
        Ok(ip) => ip.is_loopback() || ip.is_unspecified(),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    }
}

#[derive(Clone)]
pub enum RequestBody {
    Empty,
    Text(String),
    Bytes(Vec<u8>),
}

#[derive(Clone)]
pub enum RequestHeader {
    Text(String, String),
    Bytes(String, Vec<u8>),
}

#[derive(Clone)]
pub struct RequestSpec {
    pub method: String,
    pub url: String,
    pub headers: Vec<RequestHeader>,
    pub body: RequestBody,
}

impl RequestSpec {
    pub fn new(method: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            url: url.into(),
            headers: Vec::new(),
            body: RequestBody::Empty,
        }
    }

    pub fn with_text_headers(mut self, headers: &[(String, String)]) -> Self {
        self.headers = headers
            .iter()
            .map(|(k, v)| RequestHeader::Text(k.clone(), v.clone()))
            .collect();
        self
    }

    pub fn with_body(mut self, body: Option<String>) -> Self {
        self.body = body.map(RequestBody::Text).unwrap_or(RequestBody::Empty);
        self
    }

    pub fn render(&self, token: &str, value: &str) -> RequestSpec {
        let ph = format!("{{{token}}}");
        let rep = |s: &str| s.replace(&ph, value);
        RequestSpec {
            method: self.method.clone(),
            url: rep(&self.url),
            headers: self.headers.iter().map(|h| h.render(&rep)).collect(),
            body: self.body.render(&rep),
        }
    }
}

impl RequestHeader {
    fn render(&self, rep: &impl Fn(&str) -> String) -> Self {
        match self {
            RequestHeader::Text(k, v) => RequestHeader::Text(k.clone(), rep(v)),
            RequestHeader::Bytes(k, v) => RequestHeader::Bytes(k.clone(), v.clone()),
        }
    }
}

impl RequestBody {
    fn render(&self, rep: &impl Fn(&str) -> String) -> Self {
        match self {
            RequestBody::Empty => RequestBody::Empty,
            RequestBody::Text(v) => RequestBody::Text(rep(v)),
            RequestBody::Bytes(v) => RequestBody::Bytes(v.clone()),
        }
    }
}

pub fn pct_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

pub const RAW_CAP: usize = 64 * 1024;
pub const NO_SNIPPET_LEN: usize = 0;

#[derive(Serialize, Clone, Default)]
pub struct Outcome {
    pub status: u16,
    pub latency_ms: u64,
    // Microsecond latency; sub-ms side-channels truncate to 0 in latency_ms.
    pub latency_us: u64,
    pub body_len: usize,
    pub body_sha8: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub snippet: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip)]
    pub body_raw: Vec<u8>,
    // Full response headers (name, value), duplicates preserved (e.g. Set-Cookie).
    #[serde(skip)]
    pub headers: Vec<(String, String)>,
}

pub fn header_str(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
}

/// First response header matching `name` case-insensitively.
pub fn find_header(out: &Outcome, name: &str) -> Option<String> {
    out.headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.clone())
}

pub async fn send_once(client: &Client, spec: &RequestSpec, snippet_len: usize) -> Outcome {
    let start = Instant::now();
    let Ok(method) = Method::from_bytes(spec.method.to_uppercase().as_bytes()) else {
        return Outcome {
            error: Some(format!("invalid method '{}'", spec.method)),
            ..Default::default()
        };
    };
    let request = match apply_request(client.request(method, spec.url.as_str()), spec) {
        Ok(request) => request,
        Err(error) => {
            return Outcome {
                error: Some(error),
                ..Default::default()
            };
        }
    };
    match request.send().await {
        Ok(resp) => read_response(resp, start, snippet_len).await,
        Err(e) => Outcome {
            latency_ms: start.elapsed().as_millis() as u64,
            latency_us: start.elapsed().as_micros() as u64,
            error: Some(e.to_string()),
            ..Default::default()
        },
    }
}

fn apply_request(
    mut request: RequestBuilder,
    spec: &RequestSpec,
) -> Result<RequestBuilder, String> {
    for header in &spec.headers {
        request = match header {
            RequestHeader::Text(k, v) => request.header(k.as_str(), v.as_str()),
            RequestHeader::Bytes(k, v) => request.header(k.as_str(), raw_header(v)?),
        };
    }
    Ok(match &spec.body {
        RequestBody::Empty => request,
        RequestBody::Text(body) => request.body(body.clone()),
        RequestBody::Bytes(body) => request.body(body.clone()),
    })
}

pub(crate) fn raw_header(bytes: &[u8]) -> Result<HeaderValue, String> {
    HeaderValue::from_bytes(bytes)
        .map_err(|_| "header value rejected (CR/LF/NUL/DEL/control byte)".into())
}

fn collect_headers(headers: &reqwest::header::HeaderMap) -> Vec<(String, String)> {
    headers
        .iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|v| (k.as_str().to_string(), v.to_string()))
        })
        .collect()
}

async fn read_response(resp: reqwest::Response, start: Instant, snippet_len: usize) -> Outcome {
    let status = resp.status().as_u16();
    let server = header_str(resp.headers(), SERVER);
    let location = header_str(resp.headers(), LOCATION);
    let content_type = header_str(resp.headers(), CONTENT_TYPE);
    let headers = collect_headers(resp.headers());
    match resp.bytes().await {
        Ok(bytes) => Outcome {
            status,
            latency_ms: start.elapsed().as_millis() as u64,
            latency_us: start.elapsed().as_micros() as u64,
            body_len: bytes.len(),
            body_sha8: util::sha8(&bytes),
            server,
            location,
            content_type,
            snippet: util::truncate(&String::from_utf8_lossy(&bytes), snippet_len),
            error: None,
            body_raw: bytes[..bytes.len().min(RAW_CAP)].to_vec(),
            headers,
        },
        Err(e) => Outcome {
            status,
            server,
            location,
            error: Some(format!("body read: {e}")),
            ..Default::default()
        },
    }
}

const STATUS_CLASS_DIVISOR: u16 = 100;
pub const NOT_FOUND: u16 = 404;
/// The status an `Outcome` carries when no response arrived.
pub const NO_RESPONSE: u16 = 0;
const SUCCESS_MIN: u16 = 200;
const SUCCESS_MAX_EXCLUSIVE: u16 = 300;
const REDIRECT_MAX_EXCLUSIVE: u16 = 400;
const UNAUTHORIZED: u16 = 401;
const FORBIDDEN: u16 = 403;

pub fn status_class(status: u16) -> u16 {
    status / STATUS_CLASS_DIVISOR
}

pub fn is_success(status: u16) -> bool {
    (SUCCESS_MIN..SUCCESS_MAX_EXCLUSIVE).contains(&status)
}

/// Operation reached its handler: 2xx, or a 3xx we don't follow (POST-redirect-GET).
pub fn reached_operation(status: u16) -> bool {
    (SUCCESS_MIN..REDIRECT_MAX_EXCLUSIVE).contains(&status)
}

/// The server actively refused the actor (the access-control signal we need a differential on).
pub fn is_denied(status: u16) -> bool {
    matches!(status, UNAUTHORIZED | FORBIDDEN)
}

pub fn resolve_url(base: Option<&str>, target: &str) -> anyhow::Result<String> {
    if target.starts_with("http://") || target.starts_with("https://") {
        return Ok(target.to_string());
    }
    let Some(base) = base else {
        anyhow::bail!("no base_url configured; pass a full URL or set http.base_url")
    };
    Ok(format!(
        "{}/{}",
        base.trim_end_matches('/'),
        target.trim_start_matches('/')
    ))
}

#[cfg(test)]
mod tests;
