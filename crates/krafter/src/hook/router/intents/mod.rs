//! The intent table, in priority order: the first matching intent wins.

mod check;
mod contract;
mod quality;
mod red_team;

pub struct Intent {
    pub skill: &'static str,
    /// Substring phrases. A prompt matching one of these is a candidate.
    pub verbs: &'static [&'static str],
    /// Whole words that must also appear; empty means the verbs are specific
    /// enough on their own.
    pub nouns: &'static [&'static str],
    pub reason: &'static str,
}

pub const INTENTS: &[Intent] = &[
    red_team::INTENT,
    contract::INTENT,
    quality::INTENT,
    check::INTENT,
];
