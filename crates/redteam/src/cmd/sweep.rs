use crate::cmd::cov;
use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use futures::{StreamExt, stream};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const PRIVATE_SNIPPET_LEN: usize = 160;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let spec = cmd::base_spec(
        ctx,
        &args.method,
        &args.url,
        &args.headers,
        args.body.clone(),
    )?;
    let ids = collect(&args)?;
    if ids.is_empty() {
        anyhow::bail!("no ids — pass --ids, --ids-file, or --range");
    }
    let clients = Clients::new(ctx, args.compare.as_deref())?;
    eprintln!(
        "krafter: sweep: {} ids against {} (compare={})",
        ids.len(),
        spec.url,
        args.compare.as_deref().unwrap_or("none")
    );
    let hits = run_ids(&args, ctx, &ids, &spec, clients).await;
    emit(&args, spec.url, ids.len(), hits);
    Ok(())
}

#[derive(Clone)]
struct Clients {
    a: reqwest::Client,
    anon: reqwest::Client,
    b: Option<reqwest::Client>,
}

impl Clients {
    fn new(ctx: &Ctx, compare: Option<&str>) -> anyhow::Result<Self> {
        Ok(Self {
            a: ctx.client_for(None)?,
            anon: ctx.client_for(Some("anon"))?,
            b: compare.map(|p| ctx.client_for(Some(p))).transpose()?,
        })
    }
}

async fn run_ids(
    args: &Args,
    ctx: &Ctx,
    ids: &[String],
    spec: &http::RequestSpec,
    clients: Clients,
) -> Vec<Hit> {
    stream::iter(ids.iter().cloned())
        .map(|id| run_one(id, spec.clone(), clients.clone()))
        .buffer_unordered(args.concurrency.unwrap_or(ctx.concurrency))
        .collect()
        .await
}

async fn run_one(id: String, spec: http::RequestSpec, clients: Clients) -> Hit {
    let spec = spec.render("id", &id);
    let a = http::send_once(&clients.a, &spec, PRIVATE_SNIPPET_LEN).await;
    let anon = http::send_once(&clients.anon, &spec, http::NO_SNIPPET_LEN).await;
    let b = match &clients.b {
        Some(client) => Some(http::send_once(client, &spec, http::NO_SNIPPET_LEN).await),
        None => None,
    };
    classify(id, a, anon, b)
}

const DEFAULT_METHOD: &str = "GET";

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
    pub compare: Option<String>,
    #[arg(long)]
    pub range: Option<String>,
    #[arg(long)]
    pub ids: Option<String>,
    #[arg(long)]
    pub ids_file: Option<PathBuf>,
    #[arg(long)]
    pub concurrency: Option<usize>,
}

fn classify(id: String, a: http::Outcome, anon: http::Outcome, b: Option<http::Outcome>) -> Hit {
    let a_ok = is2xx(a.status);
    let anon_ok = is2xx(anon.status);
    let fields = json_keys(&a.body_raw);
    let blocked = cov::block_reason(&a);
    let class = class_name(&a, &anon, b.as_ref(), a_ok, anon_ok);
    Hit {
        id,
        class,
        a_status: a.status,
        anon_status: anon.status,
        b_status: b.as_ref().map(|b| b.status),
        body_len: a.body_len,
        sha8: a.body_sha8,
        keys: fields.keys,
        sensitive: fields.sensitive,
        snippet: if a_ok { a.snippet } else { String::new() },
        blocked,
    }
}

fn class_name(
    a: &http::Outcome,
    anon: &http::Outcome,
    b: Option<&http::Outcome>,
    a_ok: bool,
    anon_ok: bool,
) -> &'static str {
    if a.error.is_some() {
        "error"
    } else if !a_ok {
        "denied"
    } else if anon_ok && anon.body_sha8 == a.body_sha8 {
        "public"
    } else if b.is_some_and(|b| is2xx(b.status) && b.body_sha8 == a.body_sha8)
        && !anon_ok
        && anon.error.is_none()
    {
        "cross_user_proven"
    } else if b.is_some_and(|b| b.error.is_none() && !is2xx(b.status)) {
        // Negative control: compare actor was DENIED this record, so A reading
        // it is correct per-user scoping, not cross-user access.
        "scoped"
    } else {
        "accessible"
    }
}

fn is2xx(status: u16) -> bool {
    http::is_success(status)
}

struct ExtractedFields {
    pub keys: Vec<String>,
    pub sensitive: Vec<String>,
}

fn json_keys(body: &[u8]) -> ExtractedFields {
    let Ok(Value::Object(obj)) = serde_json::from_slice::<Value>(body) else {
        return ExtractedFields {
            keys: Vec::new(),
            sensitive: Vec::new(),
        };
    };
    let mut keys: Vec<String> = obj.keys().cloned().collect();
    keys.sort();
    keys.truncate(64);
    let sensitive = keys
        .iter()
        .filter(|key| is_sensitive(key))
        .cloned()
        .collect();
    ExtractedFields { keys, sensitive }
}

fn is_sensitive(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key == "id" || key.ends_with("_id") || HINTS.iter().any(|hint| key.contains(hint))
}

const HINTS: &[&str] = &[
    "email",
    "phone",
    "ssn",
    "sin",
    "dob",
    "birth",
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "authorization",
    "credit",
    "card",
    "cvv",
    "iban",
    "address",
    "health",
    "mrn",
    "patient",
    "salary",
    "hash",
    "private",
];

struct Hit {
    pub id: String,
    pub class: &'static str,
    pub a_status: u16,
    pub anon_status: u16,
    pub b_status: Option<u16>,
    pub body_len: usize,
    pub sha8: String,
    pub keys: Vec<String>,
    pub sensitive: Vec<String>,
    pub snippet: String,
    pub blocked: Option<String>,
}

fn collect(args: &Args) -> anyhow::Result<Vec<String>> {
    if let Some(list) = &args.ids {
        return Ok(split_ids(list));
    }
    if let Some(path) = &args.ids_file {
        return Ok(split_lines(&std::fs::read_to_string(path)?));
    }
    if let Some(range) = &args.range {
        return parse_range(range);
    }
    Ok(Vec::new())
}

fn split_ids(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn split_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_range(range: &str) -> anyhow::Result<Vec<String>> {
    let Some((lo, hi)) = range.split_once('-') else {
        anyhow::bail!("--range must look like '1-1000'");
    };
    let (lo, hi) = (lo.trim().parse::<u64>()?, hi.trim().parse::<u64>()?);
    Ok((lo.min(hi)..=lo.max(hi)).map(|n| n.to_string()).collect())
}

const MAX_RESULT_ROWS: usize = 200;

fn emit(args: &Args, url: String, tested: usize, hits: Vec<Hit>) {
    let summary = Summary::from_hits(&hits);
    let verdict = summary.verdict(args.compare.is_some(), hits.len());
    let results = hits
        .iter()
        .filter(|h| h.class != "denied" && h.class != "error")
        .take(MAX_RESULT_ROWS)
        .map(hit_json)
        .collect::<Vec<_>>();
    cmd::emit(&json!({
        "tool": "sweep", "url_template": url, "compare_profile": args.compare,
        "tested": tested, "by_class": summary.by_class,
        "distinct_private_bodies": summary.distinct_private.len(),
        "blocked_responses": summary.blocked,
        "exposed_fields": summary.key_union.into_iter().collect::<Vec<_>>(),
        "sensitive_fields": summary.sensitive_union.into_iter().collect::<Vec<_>>(),
        "status": verdict.status,
        "verdict": verdict.text,
        "results": results,
    }));
}

struct Summary {
    by_class: BTreeMap<&'static str, usize>,
    distinct_private: BTreeSet<String>,
    key_union: BTreeSet<String>,
    sensitive_union: BTreeSet<String>,
    blocked: usize,
}

impl Summary {
    fn from_hits(hits: &[Hit]) -> Self {
        let mut s = Self {
            by_class: BTreeMap::new(),
            distinct_private: BTreeSet::new(),
            key_union: BTreeSet::new(),
            sensitive_union: BTreeSet::new(),
            blocked: 0,
        };
        for h in hits {
            *s.by_class.entry(h.class).or_default() += 1;
            if matches!(h.class, "accessible" | "cross_user_proven") {
                s.distinct_private.insert(h.sha8.clone());
            }
            s.blocked += h.blocked.is_some() as usize;
            s.key_union.extend(h.keys.iter().cloned());
            s.sensitive_union.extend(h.sensitive.iter().cloned());
        }
        s
    }

    fn verdict(&self, has_compare: bool, total: usize) -> Verdict {
        let count = |class| *self.by_class.get(class).unwrap_or(&0);
        let proven = count("cross_user_proven");
        let errors = count("error");
        if errors * 2 >= total {
            return Verdict::new(
                INCONCLUSIVE,
                format!("INCONCLUSIVE: {errors} of {total} requests got no response"),
            );
        }
        if self.blocked * 2 >= total && self.blocked > 0 {
            return Verdict::new(INCONCLUSIVE, "INCONCLUSIVE: majority blocked");
        }
        if proven > 0 {
            return Verdict::new(
                PROVEN,
                format!(
                    "PROVEN IDOR: actor A and compare actor both read {proven} private record(s)"
                ),
            );
        }
        if count("accessible") >= 2 && self.distinct_private.len() >= 2 {
            return Verdict::new(LIKELY, likely(has_compare));
        }
        if count("public") >= 1 {
            return Verdict::new(
                LIKELY,
                "PUBLIC EXPOSURE: unauthenticated control also reads these",
            );
        }
        Verdict::new(COULD_NOT_REPRODUCE, "no broad access from actor A")
    }
}

fn likely(has_compare: bool) -> &'static str {
    if has_compare {
        "LIKELY IDOR: actor A reads multiple private records; seed compare-owned ids to prove"
    } else {
        "LIKELY IDOR: actor A reads multiple private records; add --compare to prove"
    }
}

fn hit_json(h: &Hit) -> serde_json::Value {
    json!({"id": h.id, "class": h.class, "a_status": h.a_status, "anon_status": h.anon_status, "b_status": h.b_status, "body_len": h.body_len, "body_sha8": h.sha8, "fields": h.keys, "sensitive_fields": h.sensitive, "blocked": h.blocked, "snippet": h.snippet})
}

#[cfg(test)]
mod tests;
