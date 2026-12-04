use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http, util};
use serde_json::{Value, json};

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    if args.fields.is_empty() {
        anyhow::bail!("no candidate fields — pass --field key=value");
    }
    let base_obj = base_object(&args.body)?;
    let client = ctx.client_for(args.as_profile.as_deref())?;
    let target = Target::build(&args, ctx)?;
    let preview = vec![format!(
        "{} {} field(s) {}",
        args.method,
        target.write_url,
        args.fields.join(",")
    )];
    if ctx.authorize_mutation("bopla", &preview)? {
        return Ok(());
    }
    eprintln!(
        "krafter: bopla: {} candidate fields -> {} (mutates local test target)",
        args.fields.len(),
        target.write_url
    );
    let mut results = Vec::new();
    let mut accepted = Vec::new();
    let mut cleared = false;
    for raw in &args.fields {
        let (key, value) = parse(raw)?;
        let result = probe_field(&args, &client, &target, &base_obj, &key, &value).await;
        results.push(result_json(&key, &value, &result));
        cleared |= result.status == Status::Cleared;
        if result.status == Status::Accepted {
            accepted.push(key);
        }
    }
    let verdict = if !accepted.is_empty() {
        Verdict::new(
            PROVEN,
            format!(
                "MASS ASSIGNMENT: persisted privileged field(s): {}",
                accepted.join(", ")
            ),
        )
    } else if cleared {
        Verdict::new(
            COULD_NOT_REPRODUCE,
            "no candidate field persisted — mass assignment not observed for these keys",
        )
    } else {
        Verdict::new(
            INCONCLUSIVE,
            "INCONCLUSIVE: no field could be checked (pass --field and --read-url; reads must succeed and start without the value)",
        )
    };
    emit(args.as_profile, target, accepted, results, verdict);
    Ok(())
}

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = "PATCH")]
    pub method: String,
    #[arg(long)]
    pub read_url: Option<String>,
    #[arg(long, default_value = "{}")]
    pub body: String,
    #[arg(long = "field", value_name = "K=V")]
    pub fields: Vec<String>,
    #[arg(long = "as", value_name = "PROFILE")]
    pub as_profile: Option<String>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

fn base_object(body: &str) -> anyhow::Result<serde_json::Map<String, Value>> {
    let value: Value =
        serde_json::from_str(body).map_err(|e| anyhow::anyhow!("--body is not valid JSON: {e}"))?;
    value
        .as_object()
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("--body must be a JSON object"))
}

fn parse(raw: &str) -> anyhow::Result<(String, Value)> {
    let (key, value) = raw
        .split_once('=')
        .ok_or_else(|| anyhow::anyhow!("--field must be key=value"))?;
    let value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
    Ok((key.trim().to_string(), value))
}

fn persisted(body: &[u8], key: &str, value: &Value) -> bool {
    matches!(serde_json::from_slice::<Value>(body), Ok(Value::Object(obj)) if obj.get(key) == Some(value))
}

const WRITE_SNIPPET_LEN: usize = 200;

/// Mass-assignment requires a negative control: the privileged value must be
/// absent/different BEFORE the write and present AFTER, read independently.
#[derive(PartialEq)]
enum Status {
    Accepted,
    Cleared,
    Inconclusive,
}

struct ProbeResult {
    write_status: u16,
    read_status: u16,
    status: Status,
}

async fn probe_field(
    args: &Args,
    client: &reqwest::Client,
    target: &Target,
    base: &serde_json::Map<String, Value>,
    key: &str,
    value: &Value,
) -> ProbeResult {
    // Without an independent read the write echo cannot be told from a commit.
    let Some(read) = target.read_url.as_ref().map(|_| read(target)) else {
        let write = http::send_once(
            client,
            &write(args, target, base, key, value),
            WRITE_SNIPPET_LEN,
        )
        .await;
        return ProbeResult {
            write_status: write.status,
            read_status: 0,
            status: Status::Inconclusive,
        };
    };
    let before = http::send_once(client, &read, http::NO_SNIPPET_LEN).await;
    let baseline = persisted(&before.body_raw, key, value);
    let write = http::send_once(
        client,
        &write(args, target, base, key, value),
        WRITE_SNIPPET_LEN,
    )
    .await;
    let after = http::send_once(client, &read, http::NO_SNIPPET_LEN).await;
    let now = persisted(&after.body_raw, key, value);
    // No response, or the value was already there: the write cannot be judged.
    let unjudgeable =
        before.error.is_some() || write.error.is_some() || after.error.is_some() || baseline;
    ProbeResult {
        write_status: write.status,
        read_status: after.status,
        status: if unjudgeable {
            Status::Inconclusive
        } else if now {
            Status::Accepted
        } else {
            Status::Cleared
        },
    }
}

fn label(status: &Status) -> &'static str {
    match status {
        Status::Accepted => "accepted",
        Status::Cleared => "cleared",
        Status::Inconclusive => "inconclusive",
    }
}

fn result_json(key: &str, value: &Value, result: &ProbeResult) -> serde_json::Value {
    json!({"field": key, "value": value, "write_status": result.write_status, "read_status": result.read_status, "status": label(&result.status)})
}

fn emit(
    as_profile: Option<String>,
    target: Target,
    accepted: Vec<String>,
    results: Vec<serde_json::Value>,
    verdict: Verdict,
) {
    cmd::emit(&json!({
        "tool": "bopla", "write_url": target.write_url, "read_url": target.read_url,
        "as": as_profile, "status": verdict.status, "verdict": verdict.text,
        "accepted_fields": accepted, "results": results,
    }));
}

struct Target {
    pub write_url: String,
    pub read_url: Option<String>,
    pub headers: Vec<(String, String)>,
}

impl Target {
    pub fn build(args: &Args, ctx: &Ctx) -> anyhow::Result<Self> {
        let write_url = guarded(ctx, &args.url)?;
        let read_url = args
            .read_url
            .as_ref()
            .map(|url| guarded(ctx, url))
            .transpose()?;
        Ok(Self {
            write_url,
            read_url,
            headers: util::parse_headers(&args.headers),
        })
    }
}

fn write(
    args: &Args,
    target: &Target,
    base: &serde_json::Map<String, Value>,
    key: &str,
    value: &Value,
) -> http::RequestSpec {
    let mut obj = base.clone();
    obj.insert(key.to_string(), value.clone());
    http::RequestSpec::new(&args.method, &target.write_url)
        .with_text_headers(&target.headers)
        .with_body(Some(Value::Object(obj).to_string()))
}

fn read(target: &Target) -> http::RequestSpec {
    http::RequestSpec::new("GET", target.read_url.as_ref().unwrap())
        .with_text_headers(&target.headers)
}

fn guarded(ctx: &Ctx, url: &str) -> anyhow::Result<String> {
    let resolved = http::resolve_url(ctx.base_url.as_deref(), url)?;
    http::guard_target(&resolved, ctx.allow_remote, &ctx.allow_hosts)?;
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn parses_typed_then_falls_back_to_string() {
        assert_eq!(
            super::parse("is_admin=true").unwrap(),
            ("is_admin".into(), Value::Bool(true))
        );
        assert_eq!(super::parse("n=5").unwrap().1, serde_json::json!(5));
        assert_eq!(
            super::parse("role=admin").unwrap(),
            ("role".into(), Value::String("admin".into()))
        );
        assert!(super::parse("noeq").is_err());
    }

    #[test]
    fn persistence_requires_exact_echo() {
        assert!(super::persisted(
            br#"{"is_admin":true}"#,
            "is_admin",
            &Value::Bool(true)
        ));
        assert!(!super::persisted(
            br#"{"is_admin":false}"#,
            "is_admin",
            &Value::Bool(true)
        ));
        assert!(!super::persisted(
            br#"{"other":1}"#,
            "is_admin",
            &Value::Bool(true)
        ));
        assert!(!super::persisted(
            b"<html>not json</html>",
            "is_admin",
            &Value::Bool(true)
        ));
    }
}
