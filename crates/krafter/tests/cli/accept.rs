//! `krafter accept`: a finding the team decided is intended leaves every gate.

mod common;

use common::seeded;

#[test]
fn an_accepted_finding_is_recorded_with_its_reason() {
    let repo = seeded();
    let out = repo.run(&["accept", "q-1a2b3c4d5e", "--reason", "planned complexity"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let file = repo.read(".krafter/accepted");
    assert!(file.contains("q-1a2b3c4d5e planned complexity"), "{file}");
    assert!(file.starts_with('#'), "the file explains itself: {file}");
}

#[test]
fn an_empty_reason_is_refused() {
    let repo = seeded();
    let out = repo.run(&["accept", "q-1a2b3c4d5e", "--reason", "   "]);
    assert_ne!(out.code, 0);
    assert!(out.stderr.contains("--reason"), "{}", out.stderr);
    assert!(!repo.exists(".krafter/accepted"));
}

#[test]
fn listing_marks_an_id_no_finding_carries_any_more_as_stale() {
    let repo = seeded();
    repo.run(&["accept", "q-1a2b3c4d5e", "--reason", "planned"]);
    let listed = repo.run(&["accept", "--list"]);
    assert_eq!(listed.code, 0, "{}", listed.stderr);
    let doc: serde_json::Value = serde_json::from_str(&listed.stdout).unwrap();
    let rows = doc["accepted"].as_array().expect("accepted rows");
    assert_eq!(rows[0]["id"], "q-1a2b3c4d5e");
    assert_eq!(rows[0]["reason"], "planned");
    assert_eq!(rows[0]["stale"], true);
}

#[test]
fn ids_are_kept_sorted_so_two_accepts_do_not_depend_on_order() {
    let repo = seeded();
    repo.run(&["accept", "q-bbbbbbbbbb", "--reason", "second"]);
    repo.run(&["accept", "c-aaaaaaaaaa", "--reason", "first"]);
    let file = repo.read(".krafter/accepted");
    let ids: Vec<&str> = file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .collect();
    assert_eq!(ids, vec!["c-aaaaaaaaaa first", "q-bbbbbbbbbb second"]);
}
