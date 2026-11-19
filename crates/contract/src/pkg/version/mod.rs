//! Does the declared version bump cover the required one? `0.x` versions use the
//! convention that a breaking change bumps the minor version.

mod bump;

pub use bump::bump;
use bump::declared_rank;

use super::{INSUFFICIENT, LIBRARY, NOT_APPLICABLE, OK, Package};
use serde_json::{Value, json};

/// The version gate: `OK`, `INSUFFICIENT`, or `NOT_APPLICABLE` for anything that
/// does not ship a package.
pub fn version_check(pkg: &Package, required: &str) -> Value {
    let status = if pkg.kind != LIBRARY {
        NOT_APPLICABLE
    } else {
        match (
            pkg.base_version.as_deref(),
            pkg.head_version.as_deref(),
            required_rank(pkg, required),
        ) {
            (Some(base), Some(head), Some(required_rank)) => {
                if declared_rank(base, head) < required_rank {
                    INSUFFICIENT
                } else {
                    OK
                }
            }
            _ => NOT_APPLICABLE,
        }
    };
    json!({
        "base_version": pkg.base_version,
        "head_version": pkg.head_version,
        "declared_bump": bump(pkg.base_version.as_deref(), pkg.head_version.as_deref()),
        "required_bump": required,
        "status": status,
    })
}

fn required_rank(pkg: &Package, required: &str) -> Option<u8> {
    let rank = match required {
        "major" => 2,
        "minor" => 1,
        "none" => 0,
        _ => return None,
    };
    // 0.x: a breaking change bumps the minor, not the major.
    let zero_major = pkg
        .base_version
        .as_deref()
        .and_then(|v| v.split('.').next())
        .map(|major| major.trim() == "0")
        .unwrap_or(false);
    Some(if zero_major && rank == 2 { 1 } else { rank })
}
