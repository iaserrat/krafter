//! `krafter scope`: the preamble a skill loads before it measures anything.

mod common;

use common::{Repo, run, seeded};

#[test]
fn a_skill_reads_the_scope_with_one_fact_per_line() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\npub fn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
    );
    let out = repo.run(&["scope", "quality"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let text = out.stdout;
    assert!(text.contains("**Scope:** `--scope worktree"), "{text}");
    assert!(text.contains("branch `main`"), "{text}");
    assert!(text.contains("**Changed:** 1 files"), "{text}");
    assert!(
        text.contains("**Measurable by krafter quality:** 1"),
        "{text}"
    );
    assert!(text.contains("package kind `library`"), "{text}");
    assert!(
        text.contains("**Version:** base `1.2.0`, head `1.2.0`"),
        "{text}"
    );
    assert!(text.contains("**Accepted findings:** 0"), "{text}");
}

#[test]
fn the_arguments_name_the_base_and_the_paths() {
    let repo = seeded();
    repo.write("docs/note.md", "hi\n");
    let paths = repo.run(&["scope", "quality", "docs"]);
    assert!(paths.stdout.contains("--scope paths"), "{}", paths.stdout);
    assert!(
        paths.stdout.contains("**Changed:** 1 files"),
        "the path filter measures the untracked file too: {}",
        paths.stdout
    );
    assert!(paths.stdout.contains("`docs/note.md`"), "{}", paths.stdout);

    let base = repo.run(&["scope", "quality", "HEAD"]);
    assert!(base.stdout.contains("--base HEAD"), "{}", base.stdout);
}

#[test]
fn outside_a_repository_it_says_so_and_still_exits_zero() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["scope", "quality"], None);
    assert_eq!(out.code, 0);
    assert!(
        out.stdout.starts_with("krafter: "),
        "expected one explanation line, got {:?}",
        out.stdout
    );
}

#[test]
fn a_change_nothing_can_measure_stops_the_skill() {
    let repo = seeded();
    repo.write("assets/logo.svg", "<svg/>\n");
    let out = repo.run(&["scope", "red-team"]);
    assert!(out.stdout.contains("unmeasured:"), "{}", out.stdout);
    assert!(
        out.stdout.contains("Nothing in this change is measurable"),
        "{}",
        out.stdout
    );
}

#[test]
fn the_check_skill_is_not_told_to_stop() {
    let repo = Repo::new();
    repo.write("README.md", "only docs here\n");
    let out = repo.run(&["scope", "check"]);
    assert!(!out.stdout.contains("Nothing in this change is measurable"));
}
