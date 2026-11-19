//! The root manifest, read as text: the first manifest at the root wins, in the
//! order Cargo, npm, pyproject, go.mod.

use super::entry::build;
use super::manifest::{go_version, json_value, module_path, read, toml_value};
use super::{APPLICATION, Package, workspace};
use std::path::Path;

/// Detect the package from the repository's manifests.
pub fn package(repo: &Path, base_version: Option<String>) -> Package {
    let mut pkg = detect(repo, base_version);
    pkg.kind = super::entry::kind(repo, pkg.published);
    pkg.entry_points = super::entry::of(repo, pkg.tool);
    pkg
}

fn detect(repo: &Path, base_version: Option<String>) -> Package {
    if let Some(text) = read(repo, "Cargo.toml") {
        let version = toml_value(&text, "version");
        // A workspace root has no `[package]`: its facts are the members'.
        let package_name = toml_value(&text, "name");
        let published = match toml_value(&text, "publish").as_deref() {
            Some("false") => false,
            // `publish.workspace = true` inherits `[workspace.package]`.
            Some("workspace") => workspace::publishes(repo),
            Some(_) => true,
            // No `publish` key: a package publishes unless it says otherwise; a
            // workspace root publishes when one of its members does.
            None => package_name.is_some() || workspace::any_member_publishes(repo),
        };
        let name = package_name.unwrap_or_else(|| workspace::members_name(repo));
        return build(
            base_version,
            "cargo",
            name,
            published,
            version,
            "Cargo.toml",
        );
    }
    if let Some(text) = read(repo, "package.json") {
        let published = !text.contains("\"private\": true") && !text.contains("\"private\":true");
        return Package {
            kind: APPLICATION,
            manifest: Some("package.json".into()),
            tool: "npm",
            published,
            base_version,
            name: json_value(&text, "\"name\"").unwrap_or_default(),
            head_version: json_value(&text, "\"version\""),
            entry_points: Vec::new(),
        };
    }
    if let Some(text) = read(repo, "pyproject.toml") {
        let published = text.contains("[build-system]") || text.contains("build-backend");
        return Package {
            kind: APPLICATION,
            name: toml_value(&text, "name").unwrap_or_default(),
            manifest: Some("pyproject.toml".into()),
            tool: "python",
            published,
            base_version,
            head_version: toml_value(&text, "version"),
            entry_points: Vec::new(),
        };
    }
    if let Some(text) = read(repo, "go.mod") {
        return Package {
            kind: APPLICATION,
            name: module_path(&text),
            manifest: Some("go.mod".into()),
            tool: "go",
            published: true,
            base_version,
            head_version: go_version(&text),
            entry_points: Vec::new(),
        };
    }
    Package {
        kind: APPLICATION,
        name: repo
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        manifest: None,
        tool: "none",
        published: false,
        base_version,
        head_version: None,
        entry_points: Vec::new(),
    }
}
