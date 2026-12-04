use crate::cmd::cov;
use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use futures::{StreamExt, stream};
use serde_json::{Value, json};
use std::path::PathBuf;

pub const CANARY: &str = "rtkp4r4mz9";

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let client = ctx.client_for(args.as_profile.as_deref())?;
    let base = http::resolve_url(ctx.base_url.as_deref(), &args.url)?;
    http::guard_target(&base, ctx.allow_remote, &ctx.allow_hosts)?;
    let headers = crate::util::parse_headers(&args.headers);
    let names = load(&args)?;
    let baseline = sample(&args, &client, &base, &headers).await;
    eprintln!(
        "krafter: params: {} candidates in {} (noisy endpoint: {})",
        names.len(),
        args.location,
        baseline.noisy
    );
    let found = run_names(&args, ctx, &client, &base, &headers, &baseline, names).await;
    emit(base, args.location, &baseline, found);
    Ok(())
}

async fn run_names(
    args: &Args,
    ctx: &Ctx,
    client: &reqwest::Client,
    base: &str,
    headers: &[(String, String)],
    baseline: &Baseline,
    names: Vec<String>,
) -> Vec<serde_json::Value> {
    stream::iter(names.into_iter().map(|name| {
        let spec = spec(args, base, headers, &name);
        probe(client.clone(), baseline.clone(), name, spec)
    }))
    .buffer_unordered(args.concurrency.unwrap_or(ctx.concurrency))
    .filter_map(|x| async move { x })
    .collect()
    .await
}

const DEFAULT_METHOD: &str = "GET";
const DEFAULT_LOCATION: &str = "query";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_METHOD)]
    pub method: String,
    #[arg(long, default_value = DEFAULT_LOCATION, value_parser = ["query", "json", "form"])]
    pub location: String,
    #[arg(long)]
    pub body: Option<String>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
    #[arg(long)]
    pub wordlist: Option<PathBuf>,
    #[arg(long = "as", value_name = "PROFILE")]
    pub as_profile: Option<String>,
    #[arg(long)]
    pub concurrency: Option<usize>,
}

const BASELINE_JUNK_A: &str = "rtkjunk9q7w";
const BASELINE_JUNK_B: &str = "rtkjunk7e3r";

#[derive(Clone)]
struct Baseline {
    pub fp: u64,
    pub status_class: u16,
    pub len_bucket: u8,
    pub reflected: bool,
    pub noisy: bool,
    pub responded: bool,
}

async fn sample(
    args: &Args,
    client: &reqwest::Client,
    base: &str,
    headers: &[(String, String)],
) -> Baseline {
    let b1 = http::send_once(
        client,
        &spec(args, base, headers, BASELINE_JUNK_A),
        http::NO_SNIPPET_LEN,
    )
    .await;
    let b2 = http::send_once(
        client,
        &spec(args, base, headers, BASELINE_JUNK_B),
        http::NO_SNIPPET_LEN,
    )
    .await;
    let fp = cov::body_fp(&b1, CANARY, b"");
    let len_bucket = cov::len_bucket(b1.body_len);
    let status_class = http::status_class(b1.status);
    // Status flap (200/503 from rate limits or a flaky upstream) is noise too.
    let noisy = fp != cov::body_fp(&b2, CANARY, b"")
        || len_bucket != cov::len_bucket(b2.body_len)
        || status_class != http::status_class(b2.status);
    Baseline {
        fp,
        status_class,
        len_bucket,
        reflected: reflects(&b1),
        noisy,
        responded: b1.error.is_none(),
    }
}

fn reflects(outcome: &http::Outcome) -> bool {
    outcome
        .body_raw
        .windows(CANARY.len())
        .any(|w| w == CANARY.as_bytes())
}

const RESPONSE_SNIPPET_LEN: usize = 120;

async fn probe(
    client: reqwest::Client,
    baseline: Baseline,
    name: String,
    spec: http::RequestSpec,
) -> Option<serde_json::Value> {
    let outcome = http::send_once(&client, &spec, RESPONSE_SNIPPET_LEN).await;
    let reasons = reasons(&baseline, &outcome);
    (!reasons.is_empty())
        .then(|| json!({"param": name, "status": outcome.status, "reasons": reasons}))
}

fn reasons(base: &Baseline, outcome: &http::Outcome) -> Vec<String> {
    let mut out = Vec::new();
    if reflects(outcome) && !base.reflected {
        out.push("value reflected".to_string());
    }
    if !base.noisy
        && outcome.error.is_none()
        && http::status_class(outcome.status) != base.status_class
    {
        out.push(format!(
            "status {} vs baseline {}xx",
            outcome.status, base.status_class
        ));
    }
    if !base.noisy && cov::len_bucket(outcome.body_len) != base.len_bucket {
        out.push(format!("length class changed ({} bytes)", outcome.body_len));
    }
    if !base.noisy && cov::body_fp(outcome, CANARY, b"") != base.fp {
        out.push("response structure changed".to_string());
    }
    out
}

fn load(args: &Args) -> anyhow::Result<Vec<String>> {
    if let Some(path) = &args.wordlist {
        let text = std::fs::read_to_string(path)?;
        return Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect());
    }
    Ok(BUILTIN.iter().map(|s| s.to_string()).collect())
}

const BUILTIN: &[&str] = &[
    "id",
    "user",
    "user_id",
    "uid",
    "account",
    "page",
    "per_page",
    "limit",
    "offset",
    "q",
    "query",
    "search",
    "sort",
    "order",
    "fields",
    "include",
    "expand",
    "filter",
    "format",
    "callback",
    "jsonp",
    "redirect",
    "redirect_uri",
    "next",
    "url",
    "uri",
    "file",
    "path",
    "template",
    "lang",
    "locale",
    "debug",
    "test",
    "admin",
    "is_admin",
    "role",
    "token",
    "api_key",
    "access_token",
    "key",
    "secret",
    "preview",
    "draft",
    "force",
    "all",
    "raw",
];

/// A parameter that changes the response is a lead for another probe, never proof.
fn emit(base: String, location: String, baseline: &Baseline, found: Vec<serde_json::Value>) {
    let verdict = if !baseline.responded {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no response to the baseline request",
        )
    } else if found.is_empty() {
        Verdict::new(COULD_NOT_REPRODUCE, "no hidden parameters reacted")
    } else {
        Verdict::new(
            LIKELY,
            format!("{} parameter(s) the server reacts to", found.len()),
        )
    };
    cmd::emit(&json!({
        "tool": "params", "url": base, "location": location,
        "noisy_endpoint": baseline.noisy, "found": found.len(),
        "status": verdict.status, "verdict": verdict.text, "parameters": found,
    }));
}

fn spec(args: &Args, base: &str, headers: &[(String, String)], name: &str) -> http::RequestSpec {
    let injection = inject(args, base, name);
    http::RequestSpec::new(&args.method, injection.url)
        .with_text_headers(headers)
        .with_body(injection.body)
}

struct Injection {
    url: String,
    body: Option<String>,
}

fn inject(args: &Args, base: &str, name: &str) -> Injection {
    match args.location.as_str() {
        "query" => query(base, name),
        "json" => json_body(args, base, name),
        _ => form_body(args, base, name),
    }
}

fn query(base: &str, name: &str) -> Injection {
    let sep = if base.contains('?') { '&' } else { '?' };
    Injection {
        url: format!("{base}{sep}{name}={CANARY}"),
        body: None,
    }
}

fn json_body(args: &Args, base: &str, name: &str) -> Injection {
    let mut obj = args
        .body
        .as_deref()
        .and_then(|b| serde_json::from_str::<Value>(b).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    obj.insert(name.to_string(), Value::String(CANARY.into()));
    Injection {
        url: base.to_string(),
        body: Some(Value::Object(obj).to_string()),
    }
}

fn form_body(args: &Args, base: &str, name: &str) -> Injection {
    let body = match &args.body {
        Some(body) if !body.is_empty() => format!("{body}&{name}={CANARY}"),
        _ => format!("{name}={CANARY}"),
    };
    Injection {
        url: base.to_string(),
        body: Some(body),
    }
}
