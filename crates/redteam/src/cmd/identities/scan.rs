//! Seeded users, read from the repository's own fixtures and seeders.

use regex::Regex;
use std::path::Path;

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
