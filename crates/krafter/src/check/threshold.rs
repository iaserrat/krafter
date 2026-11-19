//! `--fail-on warn|fail` to the rank it trips at.

use super::Args;
use anyhow::Result;

/// The rank `--fail-on` sets, or the maximum when it is unset.
pub fn threshold(a: &Args) -> Result<u8> {
    match a.fail_on.as_deref() {
        None => Ok(u8::MAX),
        Some("warn") => Ok(1),
        Some("fail") => Ok(2),
        Some(other) => anyhow::bail!("--fail-on warn|fail (got '{other}')"),
    }
}
