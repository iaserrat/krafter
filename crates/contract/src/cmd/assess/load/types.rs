//! What a load returns: the candidates, and the files it could not read.

use crate::cmd::assess::model::Candidate;
use serde::Serialize;

/// A changed file whose contract krafter contract could not read (so findings may be missed).
#[derive(Serialize)]
pub struct Unmeasured {
    pub path: String,
    pub reason: &'static str,
}

/// Everything the report needs: ordered candidates and the honesty list.
pub struct Loaded {
    pub candidates: Vec<Candidate>,
    pub unmeasured: Vec<Unmeasured>,
}
