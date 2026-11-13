//! Branch-scope status of a coupled pair ("missed"/"covered") and the total
//! output order that puts missed co-changes first.

use crate::cmd::coupling::model::Couple;
use std::cmp::Ordering;
use std::collections::HashSet;

const MISSED: &str = "missed";
const COVERED: &str = "covered";

/// Mark the branch-side file as the anchor; "missed" if its partner was not
/// touched by the branch (the actionable signal), else "covered".
pub fn annotate(c: &mut Couple, branch: &HashSet<String>) {
    let a_in = branch.contains(&c.file_a);
    let b_in = branch.contains(&c.file_b);
    if a_in && b_in {
        c.status = COVERED.into();
        c.anchor = c.file_a.clone();
    } else if a_in {
        c.status = MISSED.into();
        c.anchor = c.file_a.clone();
    } else {
        c.status = MISSED.into();
        c.anchor = c.file_b.clone();
    }
}

/// Total order: missed first (branch scope), then degree desc, then file names.
pub fn order(x: &Couple, y: &Couple, branch_scope: bool) -> Ordering {
    if branch_scope {
        let xm = (x.status != MISSED) as u8;
        let ym = (y.status != MISSED) as u8;
        if xm != ym {
            return xm.cmp(&ym);
        }
    }
    y.degree
        .partial_cmp(&x.degree)
        .unwrap_or(Ordering::Equal)
        .then_with(|| x.file_a.cmp(&y.file_a))
        .then_with(|| x.file_b.cmp(&y.file_b))
}
