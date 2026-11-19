//! Stable ids and accepted flags for one document's candidates.

/// Give every candidate its stable id and accepted flag. Two candidates can
/// only share (path, function) when the engine saw an overloaded name, so the
/// occurrence index separates them without a line number.
pub(super) fn identify(
    cands: &mut [super::model::Candidate],
    accepted: &std::collections::BTreeSet<String>,
) {
    let mut seen: std::collections::BTreeMap<(String, String), u32> = Default::default();
    for c in cands.iter_mut() {
        let key = (c.path.clone(), c.function.clone());
        let n = seen.entry(key).or_insert(0);
        c.id = repo::id::make('q', &c.reasons[0], &c.path, &c.function, *n);
        c.accepted = accepted.contains(&c.id);
        *n += 1;
    }
}
