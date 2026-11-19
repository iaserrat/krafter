//! `krafter check`: the three sections, their gates, and the exit code a CI uses.

mod common;

use common::seeded;

#[test]
fn the_document_carries_one_section_and_one_gate_per_measurement() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\npub fn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
    );
    let out = repo.run(&["check"]);
    assert_eq!(out.code, 0, "report-only by default: {}", out.stderr);
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(doc["schema"], "krafter.check/v1");
    for section in ["quality", "contract", "surface"] {
        assert!(
            doc[section]["gate"].is_string(),
            "no gate for {section}: {doc}"
        );
    }
    assert!(doc["scope"]["mode"] == "worktree");
}

#[test]
fn a_breaking_change_without_a_bump_fails_the_contract_gate() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn total(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    let out = repo.run(&["check"]);
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(doc["contract"]["gate"], "fail", "{doc}");
    assert_eq!(doc["contract"]["version_check"]["status"], "INSUFFICIENT");
    assert_eq!(doc["gate"], "fail");
}

#[test]
fn fail_on_warn_trips_the_exit_code_and_report_only_does_not() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn total(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    assert_eq!(repo.run(&["check", "--fail-on", "warn"]).code, 2);
    assert_eq!(repo.run(&["check"]).code, 0);
    let refused = repo.run(&["check", "--fail-on", "sometimes"]);
    assert_ne!(refused.code, 0);
    assert!(refused.stderr.contains("--fail-on"), "{}", refused.stderr);
}

#[test]
fn brief_is_ten_lines_at_most_and_names_the_sections() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\npub fn sub(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
    );
    let out = repo.run(&["check", "--format", "brief"]);
    let text = out.stdout;
    assert!(text.lines().count() <= 10, "{text}");
    assert!(text.starts_with("krafter check ["), "{text}");
    for section in ["quality", "contract", "surface"] {
        assert!(text.contains(section), "{text}");
    }
}

#[test]
fn an_accepted_finding_no_longer_trips_the_gate() {
    let repo = seeded();
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    repo.write(
        "src/extra.rs",
        "pub fn total(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    let before = repo.run(&["check", "--format", "brief"]);
    let id = first_id(&repo);
    repo.run(&["accept", &id, "--reason", "renamed on purpose"]);
    let after = repo.run(&["check", "--format", "brief"]);
    assert!(before.stdout.contains(&id), "{}", before.stdout);
    assert!(!after.stdout.contains(&id), "{}", after.stdout);
}

/// The first contract finding's id, from the JSON document.
fn first_id(repo: &common::Repo) -> String {
    let out = repo.run(&["contract", "assess"]);
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    doc["candidates"][0]["id"]
        .as_str()
        .expect("a contract candidate")
        .to_string()
}
