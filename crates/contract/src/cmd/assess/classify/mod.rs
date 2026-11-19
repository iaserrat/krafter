//! Diff a file's base-side and head-side contract surfaces into reason-coded
//! candidates. Pure: same two surfaces always yield the same ordered list.

mod candidate;
mod rename;

#[cfg(test)]
mod tests;

use super::detail::{self, Detail};
use super::model::{Candidate, Reason};
use crate::surface::{Symbol, sig};
use candidate::{after_sig, at_base, before, mk};

/// Ordered candidates for one file (breaking first, then by line, then name).
/// `lang` is the surface engine's language name, which decides whether a
/// parameter rename breaks callers.
pub fn compare(before: &[Symbol], after: &[Symbol], path: &str, lang: &str) -> Vec<Candidate> {
    let after_by = index(after);
    let before_by = index(before);
    let mut out = Vec::new();
    for b in before.iter().filter(|s| s.is_public()) {
        if let Some(c) = regression(b, after_by.get(b.name.as_str()).copied(), path, lang) {
            out.push(c);
        }
    }
    for a in after.iter().filter(|s| s.is_public()) {
        let was_public = before_by
            .get(a.name.as_str())
            .is_some_and(|s| s.is_public());
        if !was_public {
            out.push(mk(Reason::Added, a, path, None, after_sig(a)));
        }
    }
    let mut out = rename::merge(out);
    out.sort_by(|x, y| {
        y.breaking
            .cmp(&x.breaking)
            .then(x.line.cmp(&y.line))
            .then_with(|| x.symbol.cmp(&y.symbol))
    });
    out
}

fn index(symbols: &[Symbol]) -> std::collections::BTreeMap<&str, &Symbol> {
    symbols.iter().map(|s| (s.name.as_str(), s)).collect()
}

/// A public base symbol vs its head counterpart: removed, restricted, changed,
/// or (None) unchanged.
fn regression(b: &Symbol, after: Option<&Symbol>, path: &str, lang: &str) -> Option<Candidate> {
    match after {
        None if b.deprecated => Some(at_base(Reason::RemovedDeprecated, b, path)),
        None => Some(at_base(Reason::Removed, b, path)),
        Some(a) if !a.is_public() => Some(mk(
            Reason::VisibilityReduced,
            a,
            path,
            before(b),
            after_sig(a),
        )),
        Some(a) if sig::canonical(&a.signature) != sig::canonical(&b.signature) => {
            changed(b, a, path, lang)
        }
        Some(_) => None,
    }
}

/// A signature change, with the detail code that decides whether it breaks.
fn changed(b: &Symbol, a: &Symbol, path: &str, lang: &str) -> Option<Candidate> {
    let detail = detail::classify(&b.signature, &a.signature, lang);
    if detail == Detail::BodyOnly {
        return None;
    }
    let mut candidate = mk(Reason::SignatureChanged, a, path, before(b), after_sig(a));
    candidate.detail = Some(detail);
    candidate.breaking = detail.breaking(lang);
    candidate.semver = if candidate.breaking {
        Reason::SignatureChanged.semver()
    } else {
        "none"
    };
    Some(candidate)
}
