//! `krafter red-team identities` — the seeded test users this repository already
//! contains, with the source line that proves it. `--login` signs one in against
//! a confirmed-local instance and stores the resulting headers as a profile.
//! Credentials are only ever taken from the repository, never invented.

use crate::cmd;
use crate::config::Ctx;
use regex::Regex;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(clap::Args)]
pub struct Args {
    /// Sign this identity in and store its headers as a profile.
    #[arg(long, value_name = "EMAIL-OR-NAME")]
    pub login: Option<String>,

    /// Login endpoint path on the local instance (default /login).
    #[arg(long, default_value = DEFAULT_PATH)]
    pub login_path: String,

    /// Profile name to store the session under.
    #[arg(long, default_value = "b")]
    pub as_profile: String,
}

pub async fn run(a: Args, ctx: &Ctx, repo_ctx: &repo::Ctx) -> anyhow::Result<()> {
    let identities = scan(&repo_ctx.repo)?;
    if let Some(who) = a.login.as_deref() {
        let identity = identity(&identities, who)?;
        let profile = login(identity, &a.login_path, ctx).await?;
        let stored = crate::config::profiles_path()?;
        crate::config::store(&stored, &a.as_profile, &profile)?;
        cmd::emit(&json!({
            "tool": "identities",
            "schema": "krafter.red-team.identities/v1",
            "login": identity.email.clone().unwrap_or_else(|| identity.name.clone()),
            "profile": a.as_profile,
            "stored": stored.to_string_lossy(),
            "headers": profile.keys().collect::<Vec<_>>(),
        }));
        return Ok(());
    }
    let rows: Vec<serde_json::Value> = identities
        .iter()
        .map(|i| {
            json!({
                "name": i.name,
                "email": i.email,
                "role": i.role,
                "has_password": i.password.is_some(),
                "source": format!("{}:{}", i.path, i.line),
            })
        })
        .collect();
    cmd::emit(&json!({
        "tool": "identities",
        "schema": "krafter.red-team.identities/v1",
        "identities": rows,
        "note": "passwords are not printed; --login uses them against the local instance only",
    }));
    Ok(())
}

/// The seeded identity the user named, by name or email. Refuses to invent one.
fn identity<'a>(identities: &'a [Identity], who: &str) -> anyhow::Result<&'a Identity> {
    identities
        .iter()
        .find(|i| {
            i.name.eq_ignore_ascii_case(who)
                || i.email
                    .as_deref()
                    .is_some_and(|e| e.eq_ignore_ascii_case(who))
        })
        .ok_or_else(|| {
            anyhow::anyhow!(
                "no seeded identity '{who}' in this repository; refusing invented credentials"
            )
        })
}

// Signing a seeded identity in against the local instance, and keeping the
// session headers a probe needs.

/// Where a site's login endpoint usually sits, when `--login-path` says nothing.
const DEFAULT_PATH: &str = "/login";

/// POST the seeded credentials to the local instance and keep the headers a
/// session needs: cookies, or an authorization header if the API returns one.
async fn login(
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

// Seeded users, read from the repository's own fixtures and seeders.

/// File kinds a seed record lives in.
const SCAN_EXTS: &[&str] = &[
    "yml", "yaml", "json", "sql", "tf", "py", "ts", "js", "rb", "php", "jsx", "tsx",
];
/// Files read before the scan stops: a repository-wide credential search is
/// bounded, not unbounded.
const MAX_FILES: usize = 400;
/// Lines around an email that may carry its password and role.
const CONTEXT_BEFORE: usize = 2;
const CONTEXT_AFTER: usize = 3;

/// One seeded user: the identity a probe can act as.
pub struct Identity {
    pub name: String,
    pub email: Option<String>,
    pub password: Option<String>,
    pub role: Option<String>,
    pub path: String,
    pub line: usize,
}

/// Seeded users from fixtures, seeders, factories and compose files. A record is
/// a small window of lines that carries an email and a password.
pub fn scan(repo: &Path) -> anyhow::Result<Vec<Identity>> {
    let Ok(listing) = repo::git(repo, &["ls-files"]) else {
        return Ok(Vec::new());
    };
    let email = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")?;
    let password =
        Regex::new(r#"(?i)(password|passwd|pwd|secret)\s*[:=]\s*["']?([^\s"',;)]{4,})"#)?;
    let role = Regex::new(r#"(?i)\brole\s*[:=]\s*["']?([A-Za-z_]{3,})"#)?;
    let mut out = Vec::new();
    for path in listing
        .lines()
        .filter(|p| SCAN_EXTS.contains(&p.rsplit('.').next().unwrap_or_default()))
        .take(MAX_FILES)
    {
        let Some(bytes) = repo::source::read_source(&repo.join(path)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        let lines: Vec<&str> = text.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let Some(found) = email.find(line) else {
                continue;
            };
            if line.trim_start().starts_with("//") || line.trim_start().starts_with('#') {
                continue;
            }
            // The password may be on this line or the few around it.
            let window = &lines
                [index.saturating_sub(CONTEXT_BEFORE)..(index + CONTEXT_AFTER).min(lines.len())];
            let joined = window.join("\n");
            let secret = password.captures(&joined).map(|c| c[2].to_string());
            let role = role
                .captures(&joined)
                .map(|c| c[1].to_lowercase())
                .filter(|r| r != "role");
            out.push(Identity {
                name: local_part(found.as_str()),
                email: Some(found.as_str().to_string()),
                password: secret,
                role,
                path: path.to_string(),
                line: index + 1,
            });
        }
    }
    out.sort_by(|a, b| (a.path.as_str(), a.line).cmp(&(b.path.as_str(), b.line)));
    Ok(out)
}

fn local_part(email: &str) -> String {
    email.split('@').next().unwrap_or(email).to_string()
}
