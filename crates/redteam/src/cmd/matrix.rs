use crate::cmd::cov;
use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http};
use futures::{StreamExt, stream};
use serde_json::json;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let url = http::resolve_url(ctx.base_url.as_deref(), &args.url)?;
    http::guard_target(&url, ctx.allow_remote, &ctx.allow_hosts)?;
    let extra = crate::util::parse_headers(&args.headers);
    let methods = methods(&args.methods);
    // A state-changing verb mutates the target even when only its status is read.
    if methods.iter().any(|m| STATE_CHANGING.contains(&m.as_str())) {
        let preview = vec![format!(
            "{} {} (state-changing verb)",
            methods.join(","),
            url
        )];
        if ctx.authorize_mutation("matrix", &preview)? {
            return Ok(());
        }
    }
    let identities = resolve(ctx, args.profiles.as_deref())?;
    eprintln!(
        "krafter: matrix: {} methods x {} identities on {}",
        methods.len(),
        identities.len(),
        url
    );
    let cells = run_cells(ctx, &methods, &identities, &url, &extra, args.body.clone()).await;
    emit(url, methods, identities, cells);
    Ok(())
}

const STATE_CHANGING: &[&str] = &["POST", "PUT", "PATCH", "DELETE"];

fn methods(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .collect()
}

async fn run_cells(
    ctx: &Ctx,
    methods: &[String],
    identities: &[Identity],
    url: &str,
    headers: &[(String, String)],
    body: Option<String>,
) -> Vec<serde_json::Value> {
    let tasks = methods
        .iter()
        .flat_map(|m| identities.iter().map(move |i| (m.clone(), i.clone())));
    stream::iter(
        tasks.map(|(method, identity)| run_cell(method, identity, url, headers, body.clone())),
    )
    .buffer_unordered(ctx.concurrency)
    .collect()
    .await
}

async fn run_cell(
    method: String,
    identity: Identity,
    url: &str,
    headers: &[(String, String)],
    body: Option<String>,
) -> serde_json::Value {
    let spec = http::RequestSpec::new(&method, url)
        .with_text_headers(headers)
        .with_body(body);
    let outcome = http::send_once(&identity.client, &spec, http::NO_SNIPPET_LEN).await;
    cell(method, identity.label, outcome)
}

const DEFAULT_METHODS: &str = "GET,POST,PUT,PATCH,DELETE";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_METHODS)]
    pub methods: String,
    #[arg(long)]
    pub profiles: Option<String>,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
    #[arg(long)]
    pub body: Option<String>,
}

#[derive(Clone)]
struct Identity {
    pub label: String,
    pub client: reqwest::Client,
}

fn resolve(ctx: &Ctx, profiles: Option<&str>) -> anyhow::Result<Vec<Identity>> {
    let mut labels = vec![
        ("default".to_string(), None),
        ("anon".to_string(), Some("anon".to_string())),
    ];
    if let Some(profiles) = profiles {
        labels.extend(split_profiles(profiles).map(|name| (name.clone(), Some(name))));
    }
    labels
        .into_iter()
        .map(|(label, profile)| {
            Ok(Identity {
                label,
                client: ctx.client_for(profile.as_deref())?,
            })
        })
        .collect()
}

fn split_profiles(raw: &str) -> impl Iterator<Item = String> + '_ {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

// Privilege-differential oracle: a function-level authz gap is a *lower-priv*
// actor reaching a state-changing verb that the endpoint actually gates.

const DEFAULT_IDENTITY: &str = "default";

struct Probe {
    pub method: String,
    pub identity: String,
    pub status: u16,
}

fn parse(cell: &serde_json::Value) -> Option<Probe> {
    Some(Probe {
        method: cell["method"].as_str()?.to_string(),
        identity: cell["identity"].as_str()?.to_string(),
        status: cell["status"].as_u64()? as u16,
    })
}

/// Flag iff a lower-priv actor reaches a state-changing verb AND the endpoint is
/// access-controlled: the authorized identity reaches the same verb, and the
/// actor is denied somewhere (proving auth is enforced, not public-by-design).
fn is_gap(p: &Probe, probes: &[Probe]) -> bool {
    p.identity != DEFAULT_IDENTITY
        && STATE_CHANGING.contains(&p.method.as_str())
        && http::reached_operation(p.status)
        && authorized_reaches(&p.method, probes)
        && actor_is_gated(&p.identity, probes)
}

fn authorized_reaches(method: &str, probes: &[Probe]) -> bool {
    probes.iter().any(|q| {
        q.identity == DEFAULT_IDENTITY && q.method == method && http::reached_operation(q.status)
    })
}

fn actor_is_gated(identity: &str, probes: &[Probe]) -> bool {
    probes
        .iter()
        .any(|q| q.identity == identity && http::is_denied(q.status))
}

fn cell(method: String, identity: String, outcome: http::Outcome) -> serde_json::Value {
    json!({
        "method": method,
        "identity": identity,
        "status": outcome.status,
        "body_len": outcome.body_len,
        "body_sha8": outcome.body_sha8,
        "blocked": cov::block_reason(&outcome),
        "error": outcome.error,
    })
}

fn emit(
    url: String,
    methods: Vec<String>,
    identities: Vec<Identity>,
    cells: Vec<serde_json::Value>,
) {
    let findings = findings(&cells);
    // A gap is differential: the same actor is denied elsewhere and the authorized
    // actor reaches the same method, so the gate exists and this call bypasses it.
    let unanswered = cells
        .iter()
        .filter(|c| c["status"].as_u64() == Some(u64::from(http::NO_RESPONSE)))
        .count();
    let verdict = verdict(findings.len(), unanswered, cells.len());
    cmd::emit(&json!({
        "tool": "matrix", "url": url, "methods": methods,
        "identities": identities.into_iter().map(|i| i.label).collect::<Vec<_>>(),
        "status": verdict.status, "verdict": verdict.text, "findings": findings,
        "matrix": cells,
    }));
}

/// An unanswered cell could be the gap, so it blocks a clean result.
fn verdict(found: usize, unanswered: usize, total: usize) -> Verdict {
    if found > 0 {
        Verdict::new(
            PROVEN,
            format!("FUNCTION-LEVEL AUTHZ GAP: {found} lower-privileged state-changing call(s)"),
        )
    } else if unanswered == total {
        Verdict::new(INCONCLUSIVE, "INCONCLUSIVE: no response from the target")
    } else if unanswered > 0 {
        Verdict::new(
            INCONCLUSIVE,
            format!("INCONCLUSIVE: {unanswered} of {total} cell(s) got no response; see `error`"),
        )
    } else {
        Verdict::new(COULD_NOT_REPRODUCE, "no function-level authz gap observed")
    }
}

fn findings(cells: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let probes: Vec<Probe> = cells.iter().filter_map(parse).collect();
    probes
        .iter()
        .filter(|p| is_gap(p, &probes))
        .map(|p| json!({
            "method": p.method, "identity": p.identity, "status": p.status,
            "note": "lower-privileged identity reaches a state-changing method the endpoint gates",
        }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, verdict};

    #[test]
    fn an_unanswered_cell_blocks_a_clean_result() {
        assert_eq!(verdict(0, 1, 10).status, INCONCLUSIVE);
        assert_eq!(verdict(0, 10, 10).status, INCONCLUSIVE);
        assert_eq!(verdict(0, 0, 10).status, COULD_NOT_REPRODUCE);
        assert_eq!(verdict(1, 3, 10).status, PROVEN);
    }
}
