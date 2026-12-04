use crate::cmd::fuzz::Args;
use crate::cmd::mut_engine::Rng;
use crate::config::Ctx;
use crate::http;
use crate::http::{RequestBody, RequestHeader};

mod build;
mod render;
mod repro;

const BOUNDARY_LEN: usize = 32;
const BOUNDARY_ALPHABET: &[u8] = b"0123456789abcdef";

fn random_boundary(rng: &mut Rng) -> String {
    let mut s = String::with_capacity(BOUNDARY_LEN);
    for _ in 0..BOUNDARY_LEN {
        s.push(BOUNDARY_ALPHABET[rng.below(BOUNDARY_ALPHABET.len())] as char);
    }
    s
}

enum Channel {
    Url,
    Header,
    Body,
    Multipart,
}

fn channel(args: &Args, url: &str, headers: &[(String, String)]) -> anyhow::Result<Channel> {
    Ok(match args.channel.as_str() {
        "url" => Channel::Url,
        "header" => Channel::Header,
        "body" => Channel::Body,
        "multipart" => Channel::Multipart,
        "auto" if url.contains("{FUZZ}") => Channel::Url,
        "auto" if headers.iter().any(|(_, v)| v.contains("{FUZZ}")) => Channel::Header,
        "auto" if args.body.as_deref().is_some_and(|b| b.contains("{FUZZ}")) => Channel::Body,
        "auto" => anyhow::bail!("no {{FUZZ}} placeholder found"),
        other => anyhow::bail!("unknown --channel '{other}'"),
    })
}

fn authority_end(url: &str) -> usize {
    let after = url.find("://").map(|i| i + 3).unwrap_or(0);
    after
        + url[after..]
            .find(['/', '?', '#'])
            .unwrap_or(url.len() - after)
}

impl Injector {
    pub fn channel_name(&self) -> &'static str {
        match self {
            Self::Url { .. } => "url",
            Self::Header { .. } => "header",
            Self::Body { .. } => "body",
            Self::Multipart { .. } => "multipart",
        }
    }
}

// Curl-flag rendering shared by repros so an emitted PoC carries the same
// method, static headers, and body the channel actually sends.

fn header_flags(headers: &[(String, String)]) -> String {
    headers
        .iter()
        .map(|(name, value)| format!(" -H '{name}: {value}'"))
        .collect()
}

fn body_flag(body: &Option<String>) -> String {
    match body {
        Some(value) => format!(" --data '{value}'"),
        None => String::new(),
    }
}

impl Injector {
    pub fn guard_setup(&self) -> anyhow::Result<()> {
        match self {
            Self::Url {
                prefix,
                suffix,
                safety,
                ..
            } => http::guard_target(
                &format!("{prefix}x{suffix}"),
                safety.allow_remote,
                &safety.allow_hosts,
            ),
            Self::Header { url, safety, .. }
            | Self::Body { url, safety, .. }
            | Self::Multipart { url, safety, .. } => {
                http::guard_target(url, safety.allow_remote, &safety.allow_hosts)
            }
        }
    }

    pub fn guard_rendered(&self, url: &str) -> bool {
        match self {
            Self::Url { safety, .. } => {
                http::guard_target(url, safety.allow_remote, &safety.allow_hosts).is_ok()
            }
            _ => true,
        }
    }
}

#[derive(Clone)]
pub(super) struct Safety {
    pub allow_remote: bool,
    pub allow_hosts: Vec<String>,
}

#[derive(Clone)]
pub enum Injector {
    Url {
        method: String,
        prefix: String,
        suffix: String,
        headers: Vec<(String, String)>,
        body: Option<String>,
        safety: Safety,
    },
    Header {
        method: String,
        url: String,
        headers: Vec<(String, String)>,
        name: String,
        prefix: Vec<u8>,
        suffix: Vec<u8>,
        body: Option<String>,
        safety: Safety,
    },
    Body {
        method: String,
        url: String,
        headers: Vec<(String, String)>,
        prefix: Vec<u8>,
        suffix: Vec<u8>,
        safety: Safety,
    },
    Multipart {
        method: String,
        url: String,
        headers: Vec<(String, String)>,
        field_name: String,
        filename: String,
        body_prefix: Vec<u8>,
        body_suffix: Vec<u8>,
        preamble: Vec<u8>,
        postamble: Vec<u8>,
        boundary: String,
        safety: Safety,
    },
}

const BOUNDARY_SEED: u64 = 0;

fn build(
    ctx: &Ctx,
    args: &Args,
    url: String,
    headers: Vec<(String, String)>,
) -> anyhow::Result<Injector> {
    let body = args
        .body
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("--channel multipart but no --body template"))?;
    let (prefix, suffix) = body
        .split_once("{FUZZ}")
        .ok_or_else(|| anyhow::anyhow!("no {{FUZZ}} in --body template"))?;
    let boundary = random_boundary(&mut crate::cmd::mut_engine::Rng::seed(BOUNDARY_SEED));
    let field_name = args.multipart_field.clone();
    let filename = args.multipart_filename.clone();
    let preamble = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"{field_name}\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    );
    let postamble = format!("\r\n--{boundary}--\r\n");
    let safety = Safety {
        allow_remote: ctx.allow_remote,
        allow_hosts: ctx.allow_hosts.clone(),
    };
    Ok(Injector::Multipart {
        method: args.method.clone(),
        url,
        headers,
        field_name,
        filename,
        body_prefix: prefix.as_bytes().to_vec(),
        body_suffix: suffix.as_bytes().to_vec(),
        preamble: preamble.into_bytes(),
        postamble: postamble.into_bytes(),
        boundary,
        safety,
    })
}

fn text_headers(headers: &[(String, String)]) -> Vec<RequestHeader> {
    headers
        .iter()
        .map(|(key, value)| RequestHeader::Text(key.clone(), value.clone()))
        .collect()
}

fn raw_header(headers: &[(String, String)], name: &str, value: Vec<u8>) -> Vec<RequestHeader> {
    let mut out = text_headers(headers);
    out.push(RequestHeader::Bytes(name.to_string(), value));
    out
}

fn text_body(body: Option<String>) -> RequestBody {
    body.map(RequestBody::Text).unwrap_or(RequestBody::Empty)
}
