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
    /// The config file, plus profiles stored by `identities --login`; a profile the
    /// config file defines wins over a stored one of the same name.
    pub fn load(path: Option<&Path>) -> anyhow::Result<Config> {
        let mut config = match candidate(path) {
            Some(p) => read_config(&p)?,
            None => Config::default(),
        };
        if let Some(home) = home() {
            for (name, headers) in read_profiles(&home.join("redteam").join(PROFILES))? {
                config.profiles.entry(name).or_insert(headers);
            }
        }
        Ok(config)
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
            .chain(home().map(|h| h.join(DEFAULT_CONFIG_NAMES[0])))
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
// profile name. A login writes here; the next run picks it up as `--profile <name>`.

const PROFILES: &str = "profiles.toml";
const PRIVATE_DIR: u32 = 0o700;
const PRIVATE_FILE: u32 = 0o600;

type Profiles = BTreeMap<String, BTreeMap<String, String>>;

/// `$KRAFTER_HOME`, else `$HOME/.krafter`.
fn home() -> Option<PathBuf> {
    std::env::var_os("KRAFTER_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".krafter")))
}

/// Where `identities --login` stores profiles.
pub fn profiles_path() -> anyhow::Result<PathBuf> {
    home()
        .map(|h| h.join("redteam").join(PROFILES))
        .ok_or_else(|| anyhow::anyhow!("no KRAFTER_HOME or HOME: cannot store a profile"))
}

/// The stored profiles; none when the file does not exist. A file that does not
/// parse is an error, so a later store cannot silently drop the profiles in it.
fn read_profiles(path: &Path) -> anyhow::Result<Profiles> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|e| {
            anyhow::anyhow!(
                "{} is not valid TOML: fix or remove it. {e}",
                path.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Profiles::new()),
        Err(e) => Err(anyhow::anyhow!("read {}: {e}", path.display())),
    }
}

/// Write (or replace) one profile, keeping the others. The headers are credentials:
/// the directory is created 0700 and the file is kept 0600.
pub fn store(path: &Path, name: &str, headers: &BTreeMap<String, String>) -> anyhow::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    let mut profiles = read_profiles(path)?;
    profiles.insert(name.to_string(), headers.clone());
    if let Some(parent) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(PRIVATE_DIR)
            .create(parent)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(PRIVATE_FILE)
        .open(path)?;
    // `mode` only applies on create; an older file may still be world-readable.
    file.set_permissions(std::fs::Permissions::from_mode(PRIVATE_FILE))?;
    file.write_all(toml::to_string(&profiles)?.as_bytes())?;
    Ok(())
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

#[cfg(test)]
mod profile_tests {
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;

    fn dir(name: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("krafter-profiles-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn stored_profile_is_private_and_keeps_the_others() {
        let path = dir("private").join("redteam").join("profiles.toml");
        let a = BTreeMap::from([("X-User".to_string(), "A".to_string())]);
        let b = BTreeMap::from([("Cookie".to_string(), "s=1".to_string())]);
        super::store(&path, "a", &a).unwrap();
        super::store(&path, "b", &b).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dir_mode = std::fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);
        let stored = super::read_profiles(&path).unwrap();
        assert_eq!(stored["a"], a);
        assert_eq!(stored["b"], b);
    }

    #[test]
    fn existing_world_readable_file_is_tightened() {
        let path = dir("tighten").join("profiles.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        super::store(&path, "a", &BTreeMap::new()).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn unparsable_file_is_refused_not_overwritten() {
        let path = dir("broken").join("profiles.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "[a\nX-User = ").unwrap();
        let err = super::store(&path, "b", &BTreeMap::new())
            .unwrap_err()
            .to_string();
        assert!(err.contains("profiles.toml"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[a\nX-User = ");
    }
}
