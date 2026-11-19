//! The evidence a finding cites: the assignment chain from the sink back to the
//! request input, in the order it was followed.

/// Follow the chain back to where the input entered, so the evidence reads
/// `id = req.query.id`, not only the last hop.
pub(super) fn evidence(reached: &[String], chain: &[(String, String)]) -> Vec<String> {
    let mut named: Vec<String> = reached.to_vec();
    let mut grew = true;
    while grew {
        grew = false;
        for (name, _) in chain {
            if named.contains(name) {
                continue;
            }
            let referenced = named.iter().any(|n| {
                chain
                    .iter()
                    .any(|(other, rhs)| other == n && super::contains_word(rhs, name))
            });
            if referenced {
                named.push(name.clone());
                grew = true;
            }
        }
    }
    let mut via: Vec<String> = Vec::new();
    for (name, rhs) in chain.iter().filter(|(name, _)| named.contains(name)) {
        let entry = format!("{name} = {rhs}");
        if !via.contains(&entry) {
            via.push(entry);
        }
    }
    via
}
