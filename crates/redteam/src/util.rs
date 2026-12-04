use sha2::{Digest, Sha256};

const SHA8_BYTES: usize = 4;

pub fn sha8(bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(bytes);
    hex::encode(&hash.finalize()[..SHA8_BYTES])
}

const DEFAULT_PORTS: &[u16] = &[
    80, 443, 1080, 2375, 3000, 3001, 3306, 4000, 4200, 5000, 5173, 5432, 5601, 6379, 7000, 8000,
    8025, 8080, 8081, 8443, 8888, 9000, 9090, 9200, 11211, 15672, 27017,
];

pub fn parse_headers(raw: &[String]) -> Vec<(String, String)> {
    raw.iter()
        .filter_map(|h| h.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

pub fn parse_ports(spec: &str) -> Vec<u16> {
    let mut ports = Vec::new();
    for tok in spec.split([',', ' ', '\t', '\n']).filter(|t| !t.is_empty()) {
        if let Some((a, b)) = tok.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.trim().parse::<u16>(), b.trim().parse::<u16>()) {
                ports.extend(a.min(b)..=a.max(b));
            }
        } else if let Ok(p) = tok.trim().parse::<u16>() {
            ports.push(p);
        }
    }
    ports.sort_unstable();
    ports.dedup();
    ports
}

pub fn default_ports() -> Vec<u16> {
    DEFAULT_PORTS.to_vec()
}

#[derive(serde::Serialize)]
pub struct Stats {
    pub count: usize,
    pub min: u64,
    pub max: u64,
    pub mean_ms: f64,
    pub median_ms: f64,
    pub p90_ms: f64,
    pub stddev_ms: f64,
}

const P90_PERCENTILE: f64 = 0.9;
const MEDIAN_PERCENTILE: f64 = 0.5;
const ROUND_2_SCALE: f64 = 100.0;

pub fn stats(samples: &[u64]) -> Option<Stats> {
    if samples.is_empty() {
        return None;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    Some(Stats {
        count: sorted.len(),
        min: sorted[0],
        max: sorted[sorted.len() - 1],
        mean_ms: round2(mean(&sorted)),
        median_ms: percentile(&sorted, MEDIAN_PERCENTILE),
        p90_ms: percentile(&sorted, P90_PERCENTILE),
        stddev_ms: round2(stddev(&sorted)),
    })
}

fn mean(samples: &[u64]) -> f64 {
    samples.iter().sum::<u64>() as f64 / samples.len() as f64
}

fn stddev(samples: &[u64]) -> f64 {
    let mean = mean(samples);
    let var = samples
        .iter()
        .map(|&x| (x as f64 - mean).powi(2))
        .sum::<f64>()
        / samples.len() as f64;
    var.sqrt()
}

fn percentile(samples: &[u64], p: f64) -> f64 {
    let idx = ((samples.len() as f64 * p) as usize).min(samples.len() - 1);
    samples[idx] as f64
}

fn round2(x: f64) -> f64 {
    (x * ROUND_2_SCALE).round() / ROUND_2_SCALE
}

const TITLE_SNIPPET_LIMIT: usize = 120;
const ELLIPSIS: char = '…';

pub fn truncate(s: &str, n: usize) -> String {
    if n == 0 {
        return String::new();
    }
    let mut out: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        out.push(ELLIPSIS);
    }
    out
}

pub fn extract_title(body: &str) -> Option<String> {
    let lower = body.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let gt = lower[start..].find('>')? + start + 1;
    let end = lower[gt..].find("</title>")? + gt;
    let title = body[gt..end].trim();
    (!title.is_empty()).then(|| truncate(title, TITLE_SNIPPET_LIMIT))
}
