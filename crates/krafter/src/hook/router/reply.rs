//! The context line the hook injects for a matched intent.

use super::Intent;

pub fn context(intent: &Intent) -> String {
    format!(
        "krafter: the `{}` skill serves this request. Before answering, load it with the Skill tool (skill \"{}\"): {}.",
        intent.skill, intent.skill, intent.reason
    )
}
