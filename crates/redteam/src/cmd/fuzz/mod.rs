use crate::cmd::cov;
use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use base64::Engine as _;
use injector::Injector;
use serde_json::json;
use session::Session;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

mod dictionary;
mod injector;
mod minimize;
mod mutate;
mod payloads;
mod session;
mod static_mode;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    if args.mutate {
        mutate::run(args, ctx).await
    } else {
        static_mode::run(args, ctx).await
    }
}

const DEFAULT_LEN_THRESHOLD: usize = 64;
const DEFAULT_MAX_EXEC: usize = 2000;
const DEFAULT_METHOD: &str = "GET";
const DEFAULT_CHANNEL: &str = "auto";
const DEFAULT_PLATEAU: usize = 8;

const DEFAULT_MULTIPART_FIELD: &str = "file";
const DEFAULT_MULTIPART_FILENAME: &str = "fuzz.bin";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_METHOD)]
    pub method: String,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
    #[arg(long)]
    pub body: Option<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long)]
    pub payloads: Option<String>,
    #[arg(long)]
    pub match_substr: Option<String>,
    #[arg(long, default_value_t = DEFAULT_LEN_THRESHOLD)]
    pub len_threshold: usize,
    #[arg(long)]
    pub concurrency: Option<usize>,
    #[arg(long)]
    pub mutate: bool,
    #[arg(long)]
    pub seed: Option<u64>,
    #[arg(long, default_value_t = DEFAULT_MAX_EXEC)]
    pub max_exec: usize,
    #[arg(long, default_value = DEFAULT_CHANNEL)]
    pub channel: String,
    #[arg(long, default_value_t = DEFAULT_PLATEAU)]
    pub plateau: usize,
    #[arg(long)]
    pub max_time_secs: Option<u64>,
    #[arg(long)]
    pub state: Option<PathBuf>,
    #[arg(long, default_value = DEFAULT_MULTIPART_FIELD)]
    pub multipart_field: String,
    #[arg(long, default_value = DEFAULT_MULTIPART_FILENAME)]
    pub multipart_filename: String,
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn b64dec(s: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD.decode(s).ok()
}

fn escape_printf(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4);
    for &byte in bytes {
        let _ = write!(out, "\\x{byte:02x}");
    }
    out
}

struct Probe<'a> {
    pub client: &'a reqwest::Client,
    pub inj: &'a Injector,
    pub base: &'a http::Outcome,
    pub canary: &'a str,
    pub lat_lower: f64,
    pub max_exec: u64,
    pub exec: &'a mut u64,
}

impl Probe<'_> {
    pub fn exhausted(&self) -> bool {
        *self.exec >= self.max_exec
    }

    pub async fn send(&mut self, payload: &[u8]) -> Option<http::Outcome> {
        if self.exhausted() {
            return None;
        }
        let spec = self.inj.spec(payload);
        if !self.inj.guard_rendered(&spec.url) {
            return None;
        }
        *self.exec += 1;
        Some(http::send_once(self.client, &spec, crate::http::NO_SNIPPET_LEN).await)
    }

    pub fn bucket(&self, o: &http::Outcome, payload: &[u8]) -> u64 {
        cov::bucket(o, self.base, self.canary, payload, self.lat_lower)
    }
}

const MAX_ANOMALIES: usize = 50;

fn emit(session: &Session) {
    let out = anomalies(session)
        .into_iter()
        .take(MAX_ANOMALIES)
        .map(|r| finding_json(r, &session.inj))
        .collect::<Vec<_>>();
    // A coverage anomaly is a lead, not proof: static mode with --match-substr proves.
    let verdict = if session.base.error.is_some() {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no response to the baseline request",
        )
    } else if out.is_empty() {
        Verdict::new(COULD_NOT_REPRODUCE, "no anomalies in this campaign")
    } else {
        Verdict::new(LIKELY, "ANOMALIES FOUND")
    };
    cmd::emit(&json!({
        "tool": "fuzz",
        "mode": "mutate",
        "status": verdict.status,
        "verdict": verdict.text,
        "seed": session.seed_val,
        "url_template": session.args.url,
        "channel": session.inj.channel_name(),
        "baseline": baseline(&session.base, session.lat_lower),
        "stats": stats(session),
        "anomalies": out,
    }));
}

fn anomalies(session: &Session) -> Vec<&cov::Repro> {
    let mut out = session.dedup.values().collect::<Vec<_>>();
    out.sort_by(|x, y| {
        cov::severity_rank(y.oracle_mask, y.family)
            .cmp(&cov::severity_rank(x.oracle_mask, x.family))
            .then(x.minimized.len().cmp(&y.minimized.len()))
            // Total order: hash-map iteration order must not reach the report.
            .then_with(|| x.minimized.cmp(&y.minimized))
    });
    out
}

fn finding_json(r: &cov::Repro, inj: &Injector) -> serde_json::Value {
    json!({
        "oracle_mask": r.oracle_mask,
        "reasons": cov::reasons(r.oracle_mask, r.family),
        "family": cov::family_name(r.family),
        "status": r.status,
        "body_len": r.body_len,
        "latency_ms": r.latency_ms,
        "payload_b64": b64(&r.payload),
        "payload_hex": hex::encode(&r.payload),
        "minimized_b64": b64(&r.minimized),
        "minimized_hex": hex::encode(&r.minimized),
        "minimized_len": r.minimized.len(),
        "found_at_exec": r.iter,
        "repro_curl": inj.repro(&r.minimized),
        "snippet": r.snippet,
    })
}

fn baseline(base: &http::Outcome, lat_lower: f64) -> serde_json::Value {
    json!({"status": base.status, "body_len": base.body_len, "lat_lower_ms": lat_lower})
}

fn stats(s: &Session) -> serde_json::Value {
    json!({"execs": s.exec, "unique_responses": s.seen.len(), "corpus_size": s.corpus.len(), "dict_size": s.dict.len(), "anomaly_buckets": s.dedup.len(), "rounds": s.rounds, "plateau_hit": s.plateau_hit})
}

type SavedCorpus = Vec<Vec<u8>>;
type SavedCoverage = Vec<u64>;
type SavedFindings = Vec<(u64, cov::Repro)>;

struct SavedStateParts {
    pub corpus: SavedCorpus,
    pub seen: SavedCoverage,
    pub findings: SavedFindings,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct FuzzState {
    pub corpus: Vec<String>,
    pub seen: Vec<u64>,
    pub findings: Vec<(u64, cov::Repro)>,
}

impl FuzzState {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn save(path: &Path, session: &Session) -> std::io::Result<()> {
        let state = Self::from_session(session);
        std::fs::write(path, serde_json::to_string(&state)?)
    }

    pub fn into_parts(self) -> SavedStateParts {
        let corpus = self.corpus.iter().filter_map(|s| b64dec(s)).collect();
        SavedStateParts {
            corpus,
            seen: self.seen,
            findings: self.findings,
        }
    }

    fn from_session(session: &Session) -> Self {
        Self {
            corpus: session.corpus.iter().map(|s| b64(&s.buf)).collect(),
            seen: session
                .seen
                .iter()
                .copied()
                .collect::<HashSet<_>>()
                .into_iter()
                .collect(),
            findings: session
                .dedup
                .iter()
                .map(|(k, v)| (*k, v.clone()))
                .collect::<HashMap<_, _>>()
                .into_iter()
                .collect(),
        }
    }
}
