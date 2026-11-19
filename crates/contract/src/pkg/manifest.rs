//! Manifest text to facts: TOML and JSON key reads, the Go module path, and the
//! declared version of a manifest given its tool.

use std::path::Path;

pub fn read(repo: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(repo.join(name)).ok()
}

/// The packaging tool a manifest file implies.
pub fn tool_for(manifest: &str) -> &'static str {
    match manifest {
        "Cargo.toml" => "cargo",
        "package.json" => "npm",
        "pyproject.toml" => "python",
        "go.mod" => "go",
        _ => "none",
    }
}

/// The declared version in a manifest's text, by tool.
pub fn version_in(text: &str, tool: &str) -> Option<String> {
    match tool {
        "cargo" | "python" => toml_value(text, "version"),
        "npm" => json_value(text, "\"version\""),
        "go" => go_version(text),
        _ => None,
    }
}

/// First `key = "value"` in a TOML file, ignoring `workspace = true` forms.
pub(super) fn toml_value(text: &str, key: &str) -> Option<String> {
    text.lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix(key)?
                .trim_start()
                .strip_prefix('=')
        })
        .map(|rest| rest.trim().trim_matches('"').to_string())
        .find(|v| !v.is_empty() && v != "true")
}

pub(super) fn json_value(text: &str, quoted_key: &str) -> Option<String> {
    let at = text.find(quoted_key)? + quoted_key.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

pub(super) fn module_path(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("module "))
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// The Go module's major version comes from its path (`/v2`), not a manifest.
pub(super) fn go_version(text: &str) -> Option<String> {
    let module = text.lines().find_map(|l| l.strip_prefix("module "))?.trim();
    let last = module.rsplit('/').next()?;
    let major = last
        .strip_prefix('v')
        .filter(|digits| !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()));
    Some(match major {
        Some(v) => format!("{v}.0.0"),
        None => "v0.0.0".to_string(),
    })
}
