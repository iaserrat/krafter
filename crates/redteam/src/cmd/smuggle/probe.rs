use super::techniques::{cl_te, te_cl, te_te_obfuscated};

pub struct Technique {
    pub name: &'static str,
    pub request_line: String,
    pub header_lines: Vec<String>,
    pub body: Vec<u8>,
}

pub(super) const CRLF: &str = "\r\n";

pub struct Probe {
    pub technique: Technique,
    pub raw_request: Vec<u8>,
}

pub fn all_techniques(
    host: &str,
    path: &str,
    method: &str,
    canary: &str,
    extra: &[(String, String)],
) -> Vec<Technique> {
    vec![
        cl_te(host, path, method, canary, extra),
        te_cl(host, path, method, canary, extra),
        te_te_obfuscated(host, path, method, canary, extra),
    ]
}

impl Probe {
    pub fn build(technique: Technique) -> Self {
        let raw = build_raw(&technique);
        Self {
            technique,
            raw_request: raw,
        }
    }
}

fn build_raw(t: &Technique) -> Vec<u8> {
    let mut r = Vec::new();
    r.extend_from_slice(t.request_line.as_bytes());
    r.extend_from_slice(CRLF.as_bytes());
    for line in &t.header_lines {
        r.extend_from_slice(line.as_bytes());
        r.extend_from_slice(CRLF.as_bytes());
    }
    r.extend_from_slice(CRLF.as_bytes());
    r.extend_from_slice(&t.body);
    r
}
