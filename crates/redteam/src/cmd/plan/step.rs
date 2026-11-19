//! One step of the plan: what to prove, how, and what is still unknown.

pub struct Step {
    pub id: String,
    pub class: &'static str,
    pub severity: &'static str,
    pub file: String,
    pub line: u32,
    pub probe: &'static str,
    pub command: String,
    pub mutating: bool,
    pub consent: bool,
    pub missing: Vec<&'static str>,
    pub ledger: String,
}
