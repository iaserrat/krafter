//! `krafter diff`: the patch every probe-as-grep sees, matching what the groups
//! measure.

mod common;

use common::seeded;

#[test]
fn the_patch_is_the_uncommitted_change() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\npub fn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
    );
    let out = repo.run(&["diff"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let patch = out.stdout;
    assert!(patch.starts_with("diff --git"), "{patch}");
    assert!(patch.contains("+++ b/src/lib.rs"), "{patch}");
    assert!(patch.contains("+pub fn sub"), "{patch}");
}

#[test]
fn a_clean_tree_produces_no_patch() {
    let repo = seeded();
    let out = repo.run(&["diff"]);
    assert_eq!(out.code, 0);
    assert!(out.stdout.trim().is_empty(), "{}", out.stdout);
}

#[test]
fn a_closed_pipe_is_not_a_panic() {
    use std::process::{Command, Stdio};
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        &(0..500)
            .map(|n| format!("pub fn f{n}() -> i32 {{\n    {n}\n}}\n"))
            .collect::<String>(),
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_krafter"))
        .args(["diff"])
        .current_dir(repo.dir.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert_eq!(out.status.code(), Some(0), "{stderr}");
}
