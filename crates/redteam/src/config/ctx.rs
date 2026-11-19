use crate::http::{self, HttpOpts};
use std::collections::BTreeMap;

pub struct Ctx {
    pub base_url: Option<String>,
    pub http: HttpOpts,
    pub concurrency: usize,
    pub allow_remote: bool,
    pub allow_hosts: Vec<String>,
    pub profiles: BTreeMap<String, BTreeMap<String, String>>,
    pub mutating: bool,
    pub dry_run: bool,
    pub finding: Option<String>,
}

impl Ctx {
    /// Mutating probes stop here unless `--mutating` was passed. `--dry-run`
    /// returns true and the caller prints what it would have sent.
    pub fn authorize_mutation(&self, probe: &str, requests: &[String]) -> anyhow::Result<bool> {
        if !self.mutating {
            anyhow::bail!(
                "{probe} changes target state: {}. Pass --mutating after the user agrees, or --dry-run to print the requests.",
                requests.join("; ")
            );
        }
        Ok(self.dry_run)
    }

    pub fn dry_run_doc(&self, probe: &str, requests: &[String]) -> serde_json::Value {
        serde_json::json!({
            "tool": probe, "dry_run": true,
            "requests": requests,
            "hint": "rerun with --mutating to send these",
        })
    }
}

impl Ctx {
    pub fn headers_for(&self, profile: Option<&str>) -> anyhow::Result<BTreeMap<String, String>> {
        match profile {
            None => Ok(self.http.headers.clone()),
            Some("anon") | Some("none") => Ok(BTreeMap::new()),
            Some(name) => self
                .profiles
                .get(name)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("unknown profile '{name}'")),
        }
    }

    pub fn client_for(&self, profile: Option<&str>) -> anyhow::Result<reqwest::Client> {
        let opts = HttpOpts {
            headers: self.headers_for(profile)?,
            ..self.http.clone()
        };
        http::build_client(&opts)
    }
}

#[cfg(test)]
mod tests;
