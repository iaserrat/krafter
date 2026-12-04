//! The plugin's files agree with each other: one release version, hooks that run
//! the launcher, and a launcher the host can execute.

use serde_json::Value;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn json(path: &str) -> Value {
    let text = std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// bin/krafter builds and caches by the crate version, so every manifest must name it.
#[test]
fn every_manifest_names_the_crate_version() {
    let version = env!("CARGO_PKG_VERSION");
    for manifest in [
        ".claude-plugin/plugin.json",
        ".codex-plugin/plugin.json",
        "package.json",
    ] {
        assert_eq!(json(manifest)["version"], version, "{manifest}");
    }
    let changelog = std::fs::read_to_string(root().join("CHANGELOG.md")).unwrap();
    assert!(
        changelog.contains(&format!("## [{version}]")),
        "CHANGELOG.md has no [{version}] section"
    );
}

#[test]
fn every_hook_runs_the_launcher() {
    let launcher = "\"${CLAUDE_PLUGIN_ROOT}/bin/krafter\" hook ";
    let hooks = json("hooks/hooks.json");
    for (event, groups) in hooks["hooks"].as_object().expect("events") {
        for group in groups.as_array().expect("groups") {
            for hook in group["hooks"].as_array().expect("hooks") {
                // A command string: Codex runs this file too and has no `args`.
                let command = hook["command"].as_str().unwrap_or_default();
                assert!(command.starts_with(launcher), "{event}: {command}");
            }
        }
    }
    // Codex rejects a hooks file with any other top-level key.
    for key in hooks.as_object().unwrap().keys() {
        assert!(["description", "hooks"].contains(&key.as_str()), "{key}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(root().join("bin/krafter"))
            .unwrap()
            .permissions()
            .mode();
        assert!(mode & 0o111 != 0, "bin/krafter must be executable");
    }
}
