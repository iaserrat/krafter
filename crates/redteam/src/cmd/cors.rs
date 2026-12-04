//! `krafter red-team cors` — CORS misconfiguration probe. Tests target with multiple
//! Origin headers and flags reflected origins, wildcard credentials,
//! null-origin acceptance, and preflight bypasses.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http, util};

const PREFLIGHT_METHOD: &str = "DELETE";

struct PreflightOutcome {
    result: CorsResult,
    issues: Vec<String>,
}

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let extra = util::parse_headers(&args.headers);
    let origins = build_origins(&args.custom_origin);
    let client = ctx.client_for(None)?;
    let mut results = Vec::new();
    let mut issues_per_origin = Vec::new();
    for origin in &origins {
        eprintln!("krafter: cors: probing origin={origin}");
        let result = probe(&client, ctx, &args.url, &args.method, origin, &extra).await?;
        let issues = classify(&result);
        issues_per_origin.push(issues);
        results.push(result);
    }
    if args.preflight {
        eprintln!("krafter: cors: probing preflight");
        let preflight = probe_preflight(&client, ctx, &args.url, &extra).await;
        results.push(preflight.result);
        issues_per_origin.push(preflight.issues);
    }
    emit(&results, &issues_per_origin);
    Ok(())
}

async fn probe_preflight(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    extra: &[(String, String)],
) -> PreflightOutcome {
    // probe() injects Origin itself; pass the preflight method header as extra.
    let mut pf_extra = vec![(
        "Access-Control-Request-Method".to_string(),
        PREFLIGHT_METHOD.to_string(),
    )];
    pf_extra.extend_from_slice(extra);
    let result = probe(client, ctx, url, "OPTIONS", EVIL_ORIGIN, &pf_extra)
        .await
        .unwrap_or_else(|_| CorsResult {
            origin: "*preflight*".into(),
            acao: None,
            acac: None,
            acam: None,
            status: 0,
        });
    let mut issues = classify(&result);
    if preflight_accepted(&result, PREFLIGHT_METHOD) {
        issues.push("preflight-accepted".to_string());
    }
    PreflightOutcome { result, issues }
}

const DEFAULT_CORS_METHOD: &str = "GET";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_CORS_METHOD)]
    pub method: String,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
    #[arg(long)]
    pub preflight: bool,
    #[arg(long = "origin", value_name = "ORIGIN")]
    pub custom_origin: Vec<String>,
}

const NULL_ORIGIN: &str = "null";
const EVIL_ORIGIN: &str = "https://evil.com";
const SUBDOMAIN_ORIGIN: &str = "https://evil.target.com";

struct CorsResult {
    pub origin: String,
    pub acao: Option<String>,
    pub acac: Option<String>,
    pub acam: Option<String>,
    pub status: u16,
}

fn build_origins(custom: &[String]) -> Vec<String> {
    if custom.is_empty() {
        vec![
            EVIL_ORIGIN.to_string(),
            NULL_ORIGIN.to_string(),
            SUBDOMAIN_ORIGIN.to_string(),
        ]
    } else {
        custom.to_vec()
    }
}

async fn probe(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    method: &str,
    origin: &str,
    extra: &[(String, String)],
) -> anyhow::Result<CorsResult> {
    let mut headers: Vec<String> = vec![format!("Origin: {origin}")];
    for (k, v) in extra {
        headers.push(format!("{k}: {v}"));
    }
    let spec = cmd::base_spec(ctx, method, url, &headers, None)?;
    let out = http::send_once(client, &spec, http::NO_SNIPPET_LEN).await;
    let acao = http::find_header(&out, "access-control-allow-origin");
    let acac = http::find_header(&out, "access-control-allow-credentials");
    let acam = http::find_header(&out, "access-control-allow-methods");
    Ok(CorsResult {
        origin: origin.to_string(),
        acao,
        acac,
        acam,
        status: out.status,
    })
}

fn emit(results: &[CorsResult], issues_per_origin: &[Vec<String>]) {
    let total_issues: usize = issues_per_origin.iter().map(|i| i.len()).sum();
    // Status 0 is no response: CORS headers that never arrived prove nothing.
    let reached = results.iter().any(|r| r.status != http::NO_RESPONSE);
    let verdict = if total_issues > 0 {
        Verdict::new(PROVEN, "CORS MISCONFIGURATION")
    } else if reached {
        Verdict::new(COULD_NOT_REPRODUCE, "CORS SAFE")
    } else {
        Verdict::new(INCONCLUSIVE, "INCONCLUSIVE: no response from the target")
    };
    let result_json: Vec<serde_json::Value> = results
        .iter()
        .zip(issues_per_origin.iter())
        .map(|(r, issues)| {
            serde_json::json!({
                "origin": r.origin,
                "acao": r.acao,
                "acac": r.acac,
                "status": r.status,
                "issues": issues,
            })
        })
        .collect();
    super::emit(&serde_json::json!({
        "probe": "cors",
        "status": verdict.status,
        "verdict": verdict.text,
        "origins_probed": results.len(),
        "total_issues": total_issues,
        "results": result_json,
    }));
}

const CREDS_TRUE: &str = "true";
const WILDCARD: &str = "*";
const NULL: &str = "null";

fn classify(r: &CorsResult) -> Vec<String> {
    let mut issues = Vec::new();
    if let Some(ref acao) = r.acao {
        if acao.as_str() == r.origin {
            issues.push("origin-reflected".to_string());
        }
        if acao == WILDCARD {
            issues.push("wildcard-allow-origin".to_string());
        }
        if acao == NULL && r.origin == *NULL {
            issues.push("null-origin-accepted".to_string());
        }
    }
    if creds_allowed(r) {
        // ACAC:true is inert unless ACAO is reflected/null/wildcard; a fixed
        // own-origin allowlist that never reflects the attacker is SAFE.
        if r.acao.as_deref() == Some(WILDCARD) {
            issues.push("wildcard-with-credentials".to_string());
        }
        issues.push("credentials-allowed".to_string());
    }
    issues
}

// Credentials matter only when the responding ACAO grants the *request* origin.
fn creds_allowed(r: &CorsResult) -> bool {
    let acac_true = r
        .acac
        .as_deref()
        .is_some_and(|v| v.eq_ignore_ascii_case(CREDS_TRUE));
    acac_true && acao_grants_origin(r)
}

fn acao_grants_origin(r: &CorsResult) -> bool {
    r.acao
        .as_deref()
        .is_some_and(|acao| acao == WILDCARD || acao == r.origin)
}

// A preflight is accepted only when the response actually grants the probe
// origin AND lists the requested method in ACAM; status alone proves nothing.
fn preflight_accepted(r: &CorsResult, method: &str) -> bool {
    let method_allowed = r.acam.as_deref().is_some_and(|acam| {
        acam.split(',')
            .any(|m| m.trim().eq_ignore_ascii_case(method))
    });
    acao_grants_origin(r) && method_allowed
}

#[cfg(test)]
mod tests {
    use super::classify;
    use super::{CorsResult, build_origins};

    fn res(origin: &str, acao: Option<&str>, acac: Option<&str>) -> CorsResult {
        CorsResult {
            origin: origin.into(),
            acao: acao.map(Into::into),
            acac: acac.map(Into::into),
            acam: None,
            status: 200,
        }
    }

    #[test]
    fn default_origins_include_evil_null_subdomain() {
        let origins = build_origins(&[]);
        assert!(origins.iter().any(|o| o == "https://evil.com"));
        assert!(origins.iter().any(|o| o == "null"));
        assert!(origins.len() >= 3);
    }

    #[test]
    fn custom_origins_replace_defaults() {
        let origins = build_origins(&["https://x.com".to_string()]);
        assert_eq!(origins, vec!["https://x.com"]);
    }

    #[test]
    fn classify_flags_reflected_origin() {
        let r = res("https://evil.com", Some("https://evil.com"), None);
        assert!(classify(&r).contains(&"origin-reflected".to_string()));
    }

    #[test]
    fn classify_flags_wildcard_with_credentials() {
        let r = res("https://x.com", Some("*"), Some("true"));
        let issues = classify(&r);
        assert!(issues.contains(&"wildcard-with-credentials".to_string()));
        assert!(issues.contains(&"credentials-allowed".to_string()));
    }

    #[test]
    fn classify_flags_null_origin() {
        let r = res("null", Some("null"), None);
        assert!(classify(&r).contains(&"null-origin-accepted".to_string()));
    }

    #[test]
    fn safe_cors_produces_no_issues() {
        let r = res("https://evil.com", Some("https://safe.com"), None);
        assert!(classify(&r).is_empty());
    }

    // Negative control: a safe own-origin allowlist that never reflects the
    // attacker is inert even with ACAC:true; it must be CLEARED.
    #[test]
    fn safe_allowlist_with_credentials_cleared() {
        let r = res(
            "https://evil.com",
            Some("https://app.example.com"),
            Some("true"),
        );
        assert!(classify(&r).is_empty(), "issues: {:?}", classify(&r));
    }

    // Reflected attacker origin + credentials is the real vuln; must be FLAGGED.
    #[test]
    fn reflected_origin_with_credentials_flagged() {
        let r = res("https://evil.com", Some("https://evil.com"), Some("true"));
        let issues = classify(&r);
        assert!(issues.contains(&"origin-reflected".to_string()));
        assert!(issues.contains(&"credentials-allowed".to_string()));
    }

    // Preflight negative control: OPTIONS that grants no method (no ACAM) is not
    // "accepted" regardless of status; preflight positive needs ACAM + ACAO.
    #[test]
    fn preflight_requires_acam_and_acao() {
        use super::preflight_accepted;
        let mut safe = res("https://evil.com", Some("https://app.example.com"), None);
        safe.acam = Some("GET, POST".into());
        assert!(!preflight_accepted(&safe, "DELETE"));

        let mut vuln = res("https://evil.com", Some("https://evil.com"), None);
        vuln.acam = Some("GET, DELETE".into());
        assert!(preflight_accepted(&vuln, "DELETE"));
    }
}
