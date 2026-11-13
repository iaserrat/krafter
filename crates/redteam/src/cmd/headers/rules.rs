use super::check::CookieCheck;
use std::collections::BTreeMap;

pub(crate) fn check_security_headers(
    headers: &BTreeMap<String, Vec<String>>,
    issues: &mut Vec<String>,
) {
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

pub(crate) fn check_cookies(cookies: &[CookieCheck], issues: &mut Vec<String>) {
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
