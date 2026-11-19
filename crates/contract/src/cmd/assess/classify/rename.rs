//! A removal and an addition whose signatures are equal once the name is removed
//! are one `RENAMED` candidate, not a break plus a new API.

use super::super::model::{Candidate, Reason};
use crate::surface::sig;

pub(super) fn merge(candidates: Vec<Candidate>) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    let mut consumed = vec![false; candidates.len()];
    for (i, removed) in candidates.iter().enumerate() {
        if removed.reason != Reason::Removed {
            continue;
        }
        let Some(shape) = removed
            .before
            .as_deref()
            .map(|sig| without_name(sig, &removed.symbol))
        else {
            continue;
        };
        let partner = candidates.iter().enumerate().find(|(j, added)| {
            !consumed[*j]
                && added.reason == Reason::Added
                && similar(&removed.symbol, &added.symbol)
                && added
                    .after
                    .as_deref()
                    .is_some_and(|a| without_name(a, &added.symbol) == shape)
        });
        let Some((j, added)) = partner else {
            continue;
        };
        consumed[i] = true;
        consumed[j] = true;
        let mut renamed = added.clone();
        renamed.reason = Reason::Renamed;
        renamed.semver = Reason::Renamed.semver();
        renamed.breaking = Reason::Renamed.breaking();
        renamed.from = Some(removed.symbol.clone());
        renamed.to = Some(added.symbol.clone());
        renamed.before = removed.before.clone();
        out.push(renamed);
    }
    for (i, candidate) in candidates.into_iter().enumerate() {
        if !consumed[i] {
            out.push(candidate);
        }
    }
    out
}

/// A rename keeps the name recognisable. `gone()` removed and `added()` added in
/// one file are equal once the name is blanked, but they are not a rename.
/// Ceiling: an edit distance of more than half the old name (or 3) is not paired,
/// so `reset` → `clear` reads as a removal plus an addition. Upgrade: rank
/// candidate pairs by call-site similarity instead of the name alone.
pub(super) fn similar(before: &str, after: &str) -> bool {
    if after.starts_with(before) || before.starts_with(after) {
        return true;
    }
    let budget = std::cmp::max(MIN_BUDGET, before.chars().count() / 2);
    distance(before, after) <= budget
}

/// The smallest edit distance that still counts as "the same name, edited".
const MIN_BUDGET: usize = 3;

/// Levenshtein distance, two rows.
pub(super) fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitution = prev[j] + usize::from(ca != cb);
            current[j + 1] = substitution.min(prev[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut prev, &mut current);
    }
    prev[b.len()]
}

/// A signature with its own name blanked out, for the rename comparison.
fn without_name(signature: &str, name: &str) -> String {
    let canonical = sig::canonical(signature);
    let Some(at) = canonical.find(name) else {
        return canonical;
    };
    let mut out = canonical.clone();
    out.replace_range(at..at + name.len(), "#");
    out
}
