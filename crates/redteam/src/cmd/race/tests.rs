use super::report::verdict;

const FIRED: usize = 20;

#[test]
fn a_dropped_run_cannot_claim_a_locked_endpoint() {
    // 15 of 20 never completed: "no race" would be indistinguishable from
    // "the requests that would have raced never arrived".
    let v = verdict(FIRED, 5, 1, 15);
    assert!(v.starts_with("INCONCLUSIVE"), "{v}");
}

#[test]
fn observed_effects_stand_even_when_some_requests_dropped() {
    // A dropped request can hide an effect, never create one.
    let v = verdict(FIRED, 5, 5, 15);
    assert!(v.starts_with("POSSIBLE RACE"), "{v}");
    assert!(v.contains("never completed"), "{v}");
}

#[test]
fn one_distinct_effect_is_not_a_race() {
    let v = verdict(FIRED, 1, 1, 0);
    assert!(v.starts_with("no race observed"), "{v}");
}

#[test]
fn distinct_effects_are_a_race() {
    let v = verdict(FIRED, 6, 6, 0);
    assert!(v.starts_with("POSSIBLE RACE"), "{v}");
}
