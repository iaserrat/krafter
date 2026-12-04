//! `krafter red-team headers` — response header security analysis. Fetches a URL,
//! inspects security headers (HSTS, CSP, XFO, X-CTO), cookie flags
//! (Secure, HttpOnly, SameSite), and Server disclosure.

use crate::cmd::ledger::row::{COULD_NOT_REPRODUCE, INCONCLUSIVE, LIKELY, PROVEN, Verdict};
use crate::config::Ctx;
use crate::{cmd, http, util};
use std::collections::BTreeMap;

pub async fn run(args: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let extra = util::parse_headers(&args.headers);
    let client = ctx.client_for(None)?;
    eprintln!("krafter: headers: scanning {}{}", args.url, args.path);
    let report_data = fetch_headers(&client, ctx, &args.url, &args.path, &extra).await?;
    emit(&report_data);
    Ok(())
}

const DEFAULT_PATH: &str = "/";

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub url: String,
    #[arg(long, default_value = DEFAULT_PATH)]
    pub path: String,
    #[arg(long = "header", value_name = "K: V")]
    pub headers: Vec<String>,
}

const SET_COOKIE: &str = "set-cookie";

struct HeaderReport {
    pub headers: BTreeMap<String, Vec<String>>,
    pub set_cookie: Vec<CookieCheck>,
    pub issues: Vec<String>,
    pub error: Option<String>,
}

struct CookieCheck {
    pub name: String,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: Option<String>,
}

async fn fetch_headers(
    client: &reqwest::Client,
    ctx: &Ctx,
    url: &str,
    path: &str,
    extra: &[(String, String)],
) -> anyhow::Result<HeaderReport> {
    let header_strs: Vec<String> = extra.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    let full_url = format!("{}{}", url.trim_end_matches('/'), path);
    let spec = cmd::base_spec(ctx, "GET", &full_url, &header_strs, None)?;
    let out = http::send_once(client, &spec, http::NO_SNIPPET_LEN).await;
    // Transport failure: an empty header map is not evidence of missing controls.
    if let Some(error) = out.error {
        return Ok(HeaderReport {
            headers: BTreeMap::new(),
            set_cookie: Vec::new(),
            issues: Vec::new(),
            error: Some(error),
        });
    }
    let mut headers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cookies = Vec::new();
    let mut issues = Vec::new();
    for (name, value) in &out.headers {
        let key = name.to_ascii_lowercase();
        if key == SET_COOKIE {
            cookies.push(parse_cookie(value));
        }
        headers.entry(key).or_default().push(value.clone());
    }
    check_security_headers(&headers, &mut issues);
    check_cookies(&cookies, &mut issues);
    Ok(HeaderReport {
        headers,
        set_cookie: cookies,
        issues,
        error: None,
    })
}

// Structural Set-Cookie attribute parsing — split on `;` and match whole
// attribute tokens so a value substring (`insecure`) cannot forge a flag.

const ATTR_SPLIT: char = ';';
const SAMESITE_PREFIX: &str = "samesite=";

fn parse_cookie(raw: &str) -> CookieCheck {
    let mut attrs = raw.split(ATTR_SPLIT).map(str::trim);
    let name = attrs
        .next()
        .and_then(|p| p.split_once('='))
        .map(|(k, _)| k.to_string())
        .unwrap_or_default();
    let attrs: Vec<String> = attrs.map(|a| a.to_ascii_lowercase()).collect();
    CookieCheck {
        name,
        secure: attrs.iter().any(|a| a == "secure"),
        http_only: attrs.iter().any(|a| a == "httponly"),
        same_site: parse_samesite(&attrs),
    }
}

fn parse_samesite(attrs: &[String]) -> Option<String> {
    attrs
        .iter()
        .find_map(|a| a.strip_prefix(SAMESITE_PREFIX))
        .map(str::to_string)
}

fn emit(report: &HeaderReport) {
    if let Some(error) = &report.error {
        super::emit(&serde_json::json!({
            "probe": "headers",
            "status": INCONCLUSIVE,
            "verdict": "HEADERS ERROR",
            "error": error,
        }));
        return;
    }
    // PROVEN only for what the ledger class (insecure_cookie) claims: a flagless cookie.
    let weak_cookie = report
        .set_cookie
        .iter()
        .any(|c| !c.secure || !c.http_only || c.same_site.is_none());
    let verdict = if weak_cookie {
        Verdict::new(PROVEN, "INSECURE COOKIE")
    } else if !report.issues.is_empty() {
        Verdict::new(LIKELY, "HEADER ISSUES FOUND")
    } else {
        Verdict::new(COULD_NOT_REPRODUCE, "HEADERS SAFE")
    };
    let cookies: Vec<serde_json::Value> = report
        .set_cookie
        .iter()
        .map(|c| {
            serde_json::json!({
                "name": c.name,
                "secure": c.secure,
                "http_only": c.http_only,
                "same_site": c.same_site,
            })
        })
        .collect();
    super::emit(&serde_json::json!({
        "probe": "headers",
        "status": verdict.status,
        "verdict": verdict.text,
        "headers": report.headers,
        "cookie_count": report.set_cookie.len(),
        "cookies": cookies,
        "issue_count": report.issues.len(),
        "issues": report.issues,
    }));
}

fn check_security_headers(headers: &BTreeMap<String, Vec<String>>, issues: &mut Vec<String>) {
    if !headers.contains_key("strict-transport-security") {
        issues.push("missing-hsts".into());
    }
    if !headers.contains_key("x-frame-options") && !headers.contains_key("content-security-policy")
    {
        issues.push("missing-frame-protection".into());
    }
    if !headers.contains_key("x-content-type-options") {
        issues.push("missing-x-content-type-options".into());
    }
    if !headers.contains_key("content-security-policy") {
        issues.push("missing-csp".into());
    }
    if headers.contains_key("server") {
        issues.push("server-header-disclosed".into());
    }
    if let Some(csp) = headers
        .get("content-security-policy")
        .and_then(|v| v.first())
    {
        if csp.contains("unsafe-inline") {
            issues.push("csp-allows-unsafe-inline".into());
        }
        if csp.contains("unsafe-eval") {
            issues.push("csp-allows-unsafe-eval".into());
        }
    }
}

fn check_cookies(cookies: &[CookieCheck], issues: &mut Vec<String>) {
    for c in cookies {
        if !c.secure {
            issues.push(format!("cookie-{}-missing-secure", c.name));
        }
        if !c.http_only {
            issues.push(format!("cookie-{}-missing-httponly", c.name));
        }
        if c.same_site.is_none() {
            issues.push(format!("cookie-{}-missing-samesite", c.name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CookieCheck;
    use super::parse_cookie;
    use super::{check_cookies, check_security_headers};
    use std::collections::BTreeMap;

    #[test]
    fn cookie_missing_flags_reported() {
        let cookies = vec![CookieCheck {
            name: "session".into(),
            secure: false,
            http_only: false,
            same_site: None,
        }];
        let mut issues = Vec::new();
        check_cookies(&cookies, &mut issues);
        assert!(issues.iter().any(|i| i.contains("secure")));
        assert!(issues.iter().any(|i| i.contains("httponly")));
        assert!(issues.iter().any(|i| i.contains("samesite")));
    }

    #[test]
    fn cookie_with_all_flags_clean() {
        let cookies = vec![CookieCheck {
            name: "session".into(),
            secure: true,
            http_only: true,
            same_site: Some("lax".into()),
        }];
        let mut issues = Vec::new();
        check_cookies(&cookies, &mut issues);
        assert!(issues.is_empty());
    }

    #[test]
    fn missing_security_headers_flagged() {
        let headers = BTreeMap::new();
        let mut issues = Vec::new();
        check_security_headers(&headers, &mut issues);
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|i| i == "missing-hsts"));
    }

    // Value containing "secure"/"httponly" as substring must NOT set the flags.
    #[test]
    fn parse_cookie_ignores_substring_in_value() {
        let c = parse_cookie("sid=insecure-httponly-token");
        assert_eq!(c.name, "sid");
        assert!(!c.secure, "value substring must not set Secure");
        assert!(!c.http_only, "value substring must not set HttpOnly");
        assert!(
            c.same_site.is_none(),
            "value substring must not set SameSite"
        );
    }

    // Genuine attribute tokens must be parsed structurally.
    #[test]
    fn parse_cookie_reads_real_attributes() {
        let c = parse_cookie("sid=abc; Secure; HttpOnly; SameSite=Strict");
        assert!(c.secure);
        assert!(c.http_only);
        assert_eq!(c.same_site.as_deref(), Some("strict"));
    }
}
