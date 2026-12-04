use crate::http::Outcome;
pub use fingerprint::{body_fp, novelty_key};
pub use oracle::{bucket, oracle_mask};
pub use severity::{reasons, severity_rank};

mod fingerprint;
mod oracle;
mod severity;

pub const B_5XX: u8 = 1;
pub const B_RESET: u8 = 2;
pub const B_TIMEOUT: u8 = 4;
pub const B_LATENCY: u8 = 8;
pub const B_REFLECT: u8 = 16;
pub const B_ENCREFLECT: u8 = 32;
pub const B_ERRSIG: u8 = 64;
pub const B_DIFF: u8 = 128;

pub const STABLE_MASK: u8 = B_5XX | B_REFLECT | B_ENCREFLECT | B_ERRSIG | B_DIFF;
pub const NORM_BYTE: u8 = b'0';

const RATE_LIMITED_STATUS: u16 = 429;
const SERVICE_UNAVAILABLE_STATUS: u16 = 503;
const WAF_STATUS_CODES: &[u16] = &[401, 403, 406];

const WAF_SIGS: &[&str] = &[
    "cloudflare",
    "access denied",
    "request blocked",
    "attention required",
    "akamai",
    "incapsula",
    "mod_security",
    "web application firewall",
    "captcha",
];

pub fn block_reason(o: &Outcome) -> Option<String> {
    if o.error.is_some() {
        return None;
    }
    match o.status {
        RATE_LIMITED_STATUS => Some("HTTP 429 (rate-limited)".into()),
        SERVICE_UNAVAILABLE_STATUS => Some("HTTP 503 (service unavailable)".into()),
        status if WAF_STATUS_CODES.contains(&status) && has_waf_sig(o) => {
            Some(format!("WAF block signature (HTTP {})", o.status))
        }
        _ => None,
    }
}

fn has_waf_sig(o: &Outcome) -> bool {
    let lower = lower_capped(&o.body_raw);
    WAF_SIGS.iter().any(|w| contains(&lower, w.as_bytes()))
}

const LEN_4_TO_7: std::ops::RangeInclusive<usize> = 4..=7;
const LEN_8_TO_15: std::ops::RangeInclusive<usize> = 8..=15;
const LEN_16_TO_31: std::ops::RangeInclusive<usize> = 16..=31;
const LEN_32_TO_127: std::ops::RangeInclusive<usize> = 32..=127;
const LEN_128_TO_2047: std::ops::RangeInclusive<usize> = 128..=2047;
const LEN_2048_TO_65535: std::ops::RangeInclusive<usize> = 2048..=65535;
const TEXT_SNIFF_BYTES: usize = 512;

pub fn len_bucket(n: usize) -> u8 {
    match n {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        n if LEN_4_TO_7.contains(&n) => 4,
        n if LEN_8_TO_15.contains(&n) => 5,
        n if LEN_16_TO_31.contains(&n) => 6,
        n if LEN_32_TO_127.contains(&n) => 7,
        n if LEN_128_TO_2047.contains(&n) => 8,
        n if LEN_2048_TO_65535.contains(&n) => 9,
        _ => 10,
    }
}

fn ctype_class(o: &Outcome) -> &'static str {
    if let Some(class) = declared_type(o) {
        return class;
    }
    sniff_body(&o.body_raw)
}

fn declared_type(o: &Outcome) -> Option<&'static str> {
    let ct = o.content_type.as_ref()?.to_ascii_lowercase();
    ["json", "html", "xml"]
        .into_iter()
        .find(|kind| ct.contains(kind))
        .or_else(|| ct.contains("text/").then_some("text"))
}

fn sniff_body(body: &[u8]) -> &'static str {
    let body = body.trim_ascii_start();
    if body.is_empty() {
        ""
    } else if matches!(body.first(), Some(b'{' | b'[')) {
        "json"
    } else if starts_ci(body, b"<!doctype") || starts_ci(body, b"<html") {
        "html"
    } else if starts_ci(body, b"<?xml") {
        "xml"
    } else if body.iter().take(TEXT_SNIFF_BYTES).all(|&c| is_text_byte(c)) {
        "text"
    } else {
        "bin"
    }
}

fn starts_ci(body: &[u8], prefix: &[u8]) -> bool {
    body.len() >= prefix.len() && body[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn is_text_byte(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | b'\r' | b' '..=b'~')
}

struct ErrorSignature {
    pub family: &'static str,
    pub patterns: &'static [&'static str],
}

const SIGS: &[ErrorSignature] = &[
    ErrorSignature {
        family: "deser",
        patterns: &[
            "invalidclassexception",
            "classnotfoundexception",
            "objectinputstream",
            "unserialize()",
            "yaml.load",
        ],
    },
    ErrorSignature {
        family: "sql",
        patterns: &[
            "you have an error in your sql syntax",
            "unclosed quotation mark after the character string",
            "quoted string not properly terminated",
            "warning: mysqli",
            "pg_query",
            "syntax error at or near",
            "sqlite error",
            "db2 sql error",
            "[sql server]",
            "sqlstate",
        ],
    },
    ErrorSignature {
        family: "stack",
        patterns: &[
            "traceback (most recent call last)",
            "java.lang.",
            "goroutine ",
            "panic:",
            "fatal error:",
            "stack trace:",
        ],
    },
    ErrorSignature {
        family: "path",
        patterns: &["/var/www/", "root:x:0:0", "/etc/passwd"],
    },
];

fn err_family(body: &[u8]) -> Option<usize> {
    err_family_excl(body, b"")
}

fn err_family_excl(body: &[u8], exclude: &[u8]) -> Option<usize> {
    let mut lower = lower_capped(body);
    if !exclude.is_empty() {
        blank(&mut lower, &exclude.to_ascii_lowercase());
    }
    SIGS.iter()
        .enumerate()
        .find(|(_, sig)| sig.patterns.iter().any(|p| contains(&lower, p.as_bytes())))
        .map(|(i, _)| i)
}

pub fn err_family_id(o: &Outcome) -> u8 {
    err_family(&o.body_raw).map(|i| (i + 1) as u8).unwrap_or(0)
}

pub fn family_name(id: u8) -> &'static str {
    if id == 0 {
        ""
    } else {
        SIGS.get((id - 1) as usize)
            .map(|sig| sig.family)
            .unwrap_or("")
    }
}

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;
const U64_BYTES: usize = 8;

pub struct Fnv {
    state: u64,
}

impl Default for Fnv {
    fn default() -> Self {
        Self {
            state: FNV_OFFSET_BASIS,
        }
    }
}

impl Fnv {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn u8(&mut self, x: u8) {
        self.state ^= x as u64;
        self.state = self.state.wrapping_mul(FNV_PRIME);
    }

    pub fn u64(&mut self, x: u64) {
        for i in 0..U64_BYTES {
            self.u8((x >> (i * U64_BYTES)) as u8);
        }
    }

    pub fn bytes(&mut self, xs: &[u8]) {
        for &x in xs {
            self.u8(x);
        }
    }

    pub fn str(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }

    pub fn finish(&self) -> u64 {
        self.state
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Repro {
    pub payload: Vec<u8>,
    pub minimized: Vec<u8>,
    pub oracle_mask: u8,
    pub family: u8,
    pub status: u16,
    pub body_len: usize,
    pub latency_ms: u64,
    pub iter: u64,
    pub snippet: String,
}

const LOWER_CAP_BYTES: usize = 8192;

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty()
        || (needle.len() <= haystack.len() && haystack.windows(needle.len()).any(|w| w == needle))
}

pub fn proves_unescaped(payload: &[u8]) -> bool {
    payload
        .iter()
        .any(|b| matches!(b, b'<' | b'>' | b'\'' | b'"'))
}

fn lower_capped(body: &[u8]) -> Vec<u8> {
    let mut v = body[..body.len().min(LOWER_CAP_BYTES)].to_vec();
    v.make_ascii_lowercase();
    v
}

fn blank(v: &mut [u8], pat: &[u8]) {
    if pat.is_empty() || pat.len() > v.len() {
        return;
    }
    let mut i = 0;
    while i + pat.len() <= v.len() {
        if &v[i..i + pat.len()] == pat {
            v[i..i + pat.len()].fill(b' ');
            i += pat.len();
        } else {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests;
