//! Prompt routing: the intent table from CLI-CAPABILITIES §5.3, walked in
//! order. Precision over recall — a missed prompt still has the skill
//! description, a wrong route costs a wasted skill load.

mod intents;
mod reply;

#[cfg(test)]
mod tests;
mod word;

pub use intents::{INTENTS, Intent};
pub use reply::context;
use word::has_word;

/// The skill a prompt routes to, or None. A prompt that starts with `/` is an
/// explicit command and routes nowhere. Design questions ("design the
/// interface", "what methods should") name no intent, so they fall through.
pub fn route(prompt: &str) -> Option<&'static Intent> {
    let text = prompt.trim();
    if text.starts_with('/') {
        return None;
    }
    let lower = text.to_lowercase();
    INTENTS.iter().find(|intent| {
        let verb = intent
            .verbs
            .iter()
            .any(|v| lower.contains(&v.to_lowercase()));
        if !verb {
            return false;
        }
        intent.nouns.is_empty()
            || intent
                .nouns
                .iter()
                .any(|n| has_word(&lower, &n.to_lowercase()))
    })
}
