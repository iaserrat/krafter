//! No god files: a command is a directory with `mod.rs`, and shared concerns are
//! directories, never flat files.
use super::Gate;
use std::path::Path;

/// Shared modules that must be directories when they exist.
const SHARED: &[&str] = &["config", "util", "engine", "git", "http"];

pub const GATE: Gate = Gate {
    message: "architecture violation: commands and shared modules must be directories",
    run,
};

fn run(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(crates) = std::fs::read_dir(root.join("crates")) else {
        return out;
    };
    let mut srcs: Vec<_> = crates.flatten().map(|e| e.path().join("src")).collect();
    srcs.sort();
    for src in srcs {
        let rel = src.strip_prefix(root).unwrap_or(&src).display().to_string();
        for name in SHARED {
            if src.join(format!("{name}.rs")).exists() {
                out.push(format!("{rel}/{name}.rs must be a directory"));
            }
        }
        let Ok(cmds) = std::fs::read_dir(src.join("cmd")) else {
            continue;
        };
        let mut cmds: Vec<_> = cmds.flatten().map(|e| e.path()).collect();
        cmds.sort();
        for cmd in cmds {
            let name = cmd.file_name().unwrap_or_default().to_string_lossy();
            if cmd.is_dir() && !cmd.join("mod.rs").exists() {
                out.push(format!("{rel}/cmd/{name} is missing mod.rs"));
            } else if cmd.is_file() && name != "mod.rs" {
                out.push(format!("{rel}/cmd/{name} must be a module directory"));
            }
        }
    }
    out
}
