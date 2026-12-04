use crate::http;
use crate::http::HttpOpts;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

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
    /// Under `--dry-run` it emits the requests it would send and returns true: the
    /// caller stops. Otherwise mutating probes stop here unless `--mutating` was passed.
    pub fn authorize_mutation(&self, probe: &str, requests: &[String]) -> anyhow::Result<bool> {
        if self.dry_run {
            crate::cmd::emit(&serde_json::json!({
                "tool": probe, "dry_run": true,
                "requests": requests,
                "hint": "rerun with --mutating to send these",
            }));
            return Ok(true);
        }
        if !self.mutating {
            anyhow::bail!(
                "{probe} changes target state: {}. Pass --mutating after the user agrees, or --dry-run to print the requests.",
                requests.join("; ")
            );
        }
        Ok(false)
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

const DEFAULT_TIMEOUT_MS: u64 = 10_000;
const DEFAULT_CONCURRENCY: usize = 20;
const DEFAULT_USER_AGENT: &str = "rtk/0.1";

fn timeout_ms() -> u64 {
    DEFAULT_TIMEOUT_MS
}

fn concurrency() -> usize {
    DEFAULT_CONCURRENCY
}

fn user_agent() -> String {
    DEFAULT_USER_AGENT.into()
}

const DEFAULT_CONFIG_NAMES: [&str; 2] = ["redteam.toml", "rtk.toml"];

impl Config {
    pub fn load(path: Option<&Path>) -> anyhow::Result<Config> {
        match candidate(path) {
            Some(p) => read_config(&p),
            None => Ok(Config::default()),
        }
    }

    pub fn into_ctx(self, cli_allow_remote: bool) -> Ctx {
        let h = self.http;
        let concurrency = h.concurrency;
        let base_url = h.base_url.clone();
        Ctx {
            base_url,
            http: http_opts(h),
            concurrency,
            allow_remote: cli_allow_remote || self.safety.allow_remote,
            allow_hosts: self.safety.allow_hosts,
            profiles: self.profiles,
            mutating: false,
            dry_run: false,
            finding: None,
        }
    }
}

fn candidate(path: Option<&Path>) -> Option<PathBuf> {
    path.map(Path::to_path_buf).or_else(|| {
        DEFAULT_CONFIG_NAMES
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    })
}

fn read_config(path: &Path) -> anyhow::Result<Config> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("read config {}: {e}", path.display()))?;
    eprintln!("krafter: using config: {}", path.display());
    Ok(toml::from_str(&text)?)
}

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub http: HttpConfig,
    #[serde(default)]
    pub safety: SafetyConfig,
    #[serde(default)]
    pub profiles: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct HttpConfig {
    pub base_url: Option<String>,
    #[serde(default = "timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "concurrency")]
    pub concurrency: usize,
    #[serde(default)]
    pub insecure_tls: bool,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default = "user_agent")]
    pub user_agent: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            timeout_ms: timeout_ms(),
            concurrency: concurrency(),
            insecure_tls: false,
            proxy: None,
            user_agent: user_agent(),
            headers: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct SafetyConfig {
    #[serde(default)]
    pub allow_hosts: Vec<String>,
    #[serde(default)]
    pub allow_remote: bool,
}

fn http_opts(h: HttpConfig) -> HttpOpts {
    HttpOpts {
        timeout: Duration::from_millis(h.timeout_ms),
        insecure_tls: h.insecure_tls,
        proxy: h.proxy,
        user_agent: h.user_agent,
        headers: h.headers,
    }
}

impl Ctx {
    pub fn apply_overrides(
        &mut self,
        base_url: Option<String>,
        auth: &[String],
        profiles: &[String],
    ) -> anyhow::Result<()> {
        if let Some(base) = base_url {
            self.base_url = Some(base);
        }
        for header in auth {
            let (key, value) = split_header("--auth", header)?;
            self.http.headers.insert(key, value);
        }
        for profile in profiles {
            let (name, header) = profile
                .split_once(':')
                .ok_or_else(|| anyhow::anyhow!("--profile must be 'name: Header: value'"))?;
            let (key, value) = split_header("--profile", header)?;
            self.profiles
                .entry(name.trim().to_string())
                .or_default()
                .insert(key, value);
        }
        Ok(())
    }
}

fn split_header(flag: &str, raw: &str) -> anyhow::Result<(String, String)> {
    let (key, value) = raw
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("{flag} must be 'Header: value', got '{raw}'"))?;
    Ok((key.trim().to_string(), value.trim().to_string()))
}

// Stored identities: `$KRAFTER_HOME/redteam/profiles.toml`, one table per
// profile name, the same shape `redteam.toml` reads. A login writes here; the

const FILE: &str = "profiles.toml";

fn path() -> anyhow::Result<PathBuf> {
    let home = std::env::var_os("KRAFTER_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".krafter")))
        .ok_or_else(|| anyhow::anyhow!("no KRAFTER_HOME or HOME: cannot store a profile"))?;
    Ok(home.join("redteam").join(FILE))
}

/// Write (or replace) one profile, keeping the others.
pub fn store(name: &str, headers: &BTreeMap<String, String>) -> anyhow::Result<PathBuf> {
    let path = path()?;
    let mut table: toml::Table = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or_default();
    let mut profile = toml::Table::new();
    for (header, value) in headers {
        profile.insert(header.clone(), toml::Value::String(value.clone()));
    }
    table.insert(name.to_string(), toml::Value::Table(profile));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, toml::to_string(&table)?)?;
    Ok(path)
}

#[cfg(test)]
mod ctx_tests {
    use super::Ctx;

    fn ctx(mutating: bool, dry_run: bool) -> Ctx {
        Ctx {
            base_url: None,
            http: super::HttpOpts {
                timeout: std::time::Duration::from_millis(1000),
                insecure_tls: false,
                proxy: None,
                user_agent: "rtk-test".into(),
                headers: Default::default(),
            },
            concurrency: 1,
            allow_remote: false,
            allow_hosts: Vec::new(),
            profiles: Default::default(),
            mutating,
            dry_run,
            finding: None,
        }
    }

    #[test]
    fn mutation_needs_the_flag() {
        let err = ctx(false, false)
            .authorize_mutation("bopla", &["PATCH /account".into()])
            .unwrap_err()
            .to_string();
        assert!(err.contains("--mutating"), "{err}");
        assert!(err.contains("PATCH /account"), "{err}");
    }

    #[test]
    fn dry_run_is_authorized_but_tells_the_caller_to_stop() {
        let stop = ctx(true, true)
            .authorize_mutation("race", &["POST /redeem x20".into()])
            .unwrap();
        assert!(stop);
        let send = ctx(true, false)
            .authorize_mutation("race", &["POST /redeem x20".into()])
            .unwrap();
        assert!(!send);
    }

    #[test]
    fn dry_run_needs_no_mutating_flag() {
        let stop = ctx(false, true)
            .authorize_mutation("race", &["POST /redeem x20".into()])
            .unwrap();
        assert!(stop);
    }
}
