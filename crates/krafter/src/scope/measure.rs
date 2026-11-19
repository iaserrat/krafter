//! What each group can read in the changed paths.

use super::tools::language_of;

/// What each group can read in the changed paths, and what neither can.
pub(super) struct Measured<'a> {
    pub(super) quality: usize,
    pub(super) contract: usize,
    pub(super) unmeasured: Vec<&'a String>,
    by_language: std::collections::BTreeMap<&'static str, usize>,
}

impl Measured<'_> {
    pub(super) fn languages(&self) -> String {
        if self.by_language.is_empty() {
            return String::new();
        }
        let listed: Vec<String> = self
            .by_language
            .iter()
            .map(|(lang, n)| format!("{lang} {n}"))
            .collect();
        format!(" ({})", listed.join(", "))
    }
}

pub(super) fn measure(paths: &[String]) -> Measured<'_> {
    let mut measured = Measured {
        quality: 0,
        contract: 0,
        unmeasured: Vec::new(),
        by_language: Default::default(),
    };
    for path in paths {
        let quality = quality::measures(path);
        let contract = contract::measures(path);
        if !quality && !contract {
            measured.unmeasured.push(path);
            continue;
        }
        measured.quality += usize::from(quality);
        measured.contract += usize::from(contract);
        if let Some(lang) = language_of(path) {
            *measured.by_language.entry(lang).or_default() += 1;
        }
    }
    measured
}
