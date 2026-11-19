//! Drive the real compiled `krafter contract` binary and parse its JSON stdout.

use std::path::Path;
use std::process::Command;

pub fn run_contract(repo: &Path, args: &[&str]) -> serde_json::Value {
    let mut full = vec![
        "contract".to_string(),
        "--repo".to_string(),
        repo.display().to_string(),
    ];
    full.extend(args.iter().map(|s| s.to_string()));
    let out = Command::new(env!("CARGO_BIN_EXE_krafter"))
        .args(&full)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "krafter contract {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("stdout must be a single JSON document")
}

/// JSON + exit code for gate tests (does not assert success).
pub struct Run {
    pub json: serde_json::Value,
    pub code: i32,
}

pub fn run_contract_code(repo: &Path, args: &[&str]) -> Run {
    let mut full = vec![
        "contract".to_string(),
        "--repo".to_string(),
        repo.display().to_string(),
    ];
    full.extend(args.iter().map(|s| s.to_string()));
    let out = Command::new(env!("CARGO_BIN_EXE_krafter"))
        .args(&full)
        .output()
        .unwrap();
    Run {
        json: serde_json::from_slice(&out.stdout).expect("stdout must be JSON"),
        code: out.status.code().unwrap_or(-1),
    }
}

/// Candidate matching `symbol` substring in an `assess` result.
pub fn candidate<'a>(v: &'a serde_json::Value, symbol: &str) -> Option<&'a serde_json::Value> {
    let arr = v["candidates"].as_array()?;
    arr.iter()
        .find(|c| c["symbol"].as_str().unwrap_or("").contains(symbol))
}
