//! Signing a seeded identity in against the local instance, and keeping the
//! session headers a probe needs.

use super::Identity;
use crate::config::Ctx;
use std::collections::BTreeMap;

/// Where a site's login endpoint usually sits, when `--login-path` says nothing.
pub(super) const DEFAULT_PATH: &str = "/login";

/// POST the seeded credentials to the local instance and keep the headers a
/// session needs: cookies, or an authorization header if the API returns one.
pub(super) async fn login(
    identity: &Identity,
    path: &str,
    ctx: &Ctx,
) -> anyhow::Result<BTreeMap<String, String>> {
    let base = ctx
        .base_url
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("--login needs --base-url for the local instance"))?;
    crate::http::guard_target(base, ctx.allow_remote, &ctx.allow_hosts)?;
    let password = identity.password.as_deref().ok_or_else(|| {
        anyhow::anyhow!(
            "no password for '{}' in this repository; refusing to guess one",
            identity.name
        )
    })?;
    let email = identity
        .email
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("identity '{}' has no email", identity.name))?;
    let url = format!("{}{}", base.trim_end_matches('/'), path);
    let client = reqwest::Client::builder()
        .cookie_store(true)
        .build()
        .map_err(|e| anyhow::anyhow!("http client: {e}"))?;
    let body = serde_json::json!({"email": email, "password": password}).to_string();
    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .body(body)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("login against {url} failed: {e}"))?;
    if !response.status().is_success() {
        anyhow::bail!("login against {url} returned {}", response.status());
    }
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in response.headers() {
        let key = name.as_str();
        if (key.eq_ignore_ascii_case("set-cookie") || key.eq_ignore_ascii_case("authorization"))
            && let Ok(text) = value.to_str()
        {
            headers.insert(key.to_string(), text.to_string());
        }
    }
    if headers.is_empty() {
        anyhow::bail!("login against {url} set no session header; record the profile by hand");
    }
    Ok(headers)
}
