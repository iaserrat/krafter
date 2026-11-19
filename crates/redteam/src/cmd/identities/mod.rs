//! `krafter red-team identities` — the seeded test users this repository already
//! contains, with the source line that proves it. `--login` signs one in against
//! a confirmed-local instance and stores the resulting headers as a profile.
//! Credentials are only ever taken from the repository, never invented.

mod login;
mod scan;

pub use scan::{Identity, scan};

use crate::cmd;
use crate::config::Ctx;
use serde_json::json;

#[derive(clap::Args)]
pub struct Args {
    /// Sign this identity in and store its headers as a profile.
    #[arg(long, value_name = "EMAIL-OR-NAME")]
    pub login: Option<String>,

    /// Login endpoint path on the local instance (default /login).
    #[arg(long, default_value = login::DEFAULT_PATH)]
    pub login_path: String,

    /// Profile name to store the session under.
    #[arg(long, default_value = "b")]
    pub as_profile: String,
}

pub async fn run(a: Args, ctx: &Ctx, repo_ctx: &repo::Ctx) -> anyhow::Result<()> {
    let identities = scan(&repo_ctx.repo)?;
    if let Some(who) = a.login.as_deref() {
        let identity = identity(&identities, who)?;
        let profile = login::login(identity, &a.login_path, ctx).await?;
        let stored = crate::config::profiles::store(&a.as_profile, &profile)?;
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
