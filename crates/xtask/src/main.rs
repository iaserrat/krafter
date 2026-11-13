//! `cargo xtask check` — rustfmt, clippy, then the workspace's structural gates.
//! Each failure prints to stderr; the process exits 1 if anything failed.
mod gates;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: cargo xtask check";
/// Toolchain checks run before the gates, each as `cargo <args>`.
const CARGO_CHECKS: &[&[&str]] = &[
    &["fmt", "--all", "--check"],
    &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--quiet",
        "--",
        "-D",
        "warnings",
    ],
];

fn main() -> ExitCode {
    let arg = std::env::args().nth(1);
    if arg.as_deref() != Some("check") {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let root = workspace_root();
    let mut failed = false;
    for args in CARGO_CHECKS {
        let ok = Command::new(env!("CARGO"))
            .args(*args)
            .current_dir(&root)
            .status()
            .is_ok_and(|s| s.success());
        if !ok {
            failed = true;
            eprintln!("cargo {} failed", args.join(" "));
        }
    }
    for gate in gates::ALL {
        let violations = (gate.run)(&root);
        if violations.is_empty() {
            continue;
        }
        failed = true;
        eprintln!("{}", gate.message);
        for v in violations {
            eprintln!("  {v}");
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The workspace root: two levels above this crate's manifest (crates/xtask).
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/xtask sits two levels below the workspace root")
        .to_path_buf()
}
