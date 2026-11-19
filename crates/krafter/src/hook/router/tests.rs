//! The trigger sets decide whether the hook routes a prompt at all: a wrong
//! route costs a wasted skill load, a missed one still has the skill
//! description. These are the sets the plugin ships, run through the router.

use super::{INTENTS, route};
use std::path::{Path, PathBuf};

#[derive(serde::Deserialize)]
struct Query {
    query: String,
    should_trigger: bool,
}

/// `evals/triggers/<skill>.json`, relative to this crate.
fn trigger_file(skill: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evals/triggers")
        .join(format!("{skill}.json"))
}

fn queries(skill: &str) -> Vec<Query> {
    let path = trigger_file(skill);
    let text = std::fs::read_to_string(&path).expect("trigger set");
    serde_json::from_str(&text).expect("trigger set is a JSON array")
}

/// The skill file each intent belongs to, by the skill suffix in the file name.
const SKILLS: &[&str] = &["red-team", "contract", "quality", "check"];

#[test]
fn a_prompt_that_must_not_trigger_routes_nowhere() {
    let mut wrong = Vec::new();
    for skill in SKILLS {
        for q in queries(skill).into_iter().filter(|q| !q.should_trigger) {
            if let Some(intent) = route(&q.query) {
                wrong.push(format!("{:?} routed to {}", q.query, intent.skill));
            }
        }
    }
    assert!(wrong.is_empty(), "negatives routed:\n{}", wrong.join("\n"));
}

#[test]
fn at_least_ninety_percent_of_positives_reach_their_own_skill() {
    let mut misses = Vec::new();
    let mut positives = 0;
    for skill in SKILLS {
        let expected = format!("krafter:{skill}");
        for q in queries(skill).into_iter().filter(|q| q.should_trigger) {
            positives += 1;
            let hit = route(&q.query).map(|intent| intent.skill);
            if hit != Some(expected.as_str()) {
                misses.push(format!("{:?} -> {hit:?}, wanted {expected}", q.query));
            }
        }
    }
    let rate = (positives - misses.len()) as f64 / positives as f64;
    assert!(
        rate >= 0.9,
        "router hit {:.0}% of positives; misses:\n{}",
        rate * 100.0,
        misses.join("\n")
    );
}

#[test]
fn every_intent_names_a_skill_and_a_reason() {
    for intent in INTENTS {
        assert!(intent.skill.starts_with("krafter:"), "{}", intent.skill);
        assert!(!intent.verbs.is_empty(), "{} has no verbs", intent.skill);
        assert!(!intent.reason.is_empty(), "{} has no reason", intent.skill);
    }
}
