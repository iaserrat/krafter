#!/bin/bash
# A library crate whose branch removes a public function and renames a parameter.
set -euo pipefail
git init -q -b main
mkdir -p src
cat > Cargo.toml <<'TOML'
[package]
name = "tally"
version = "1.2.0"
edition = "2021"
TOML
cat > src/lib.rs <<'RS'
/// Adds `amount` to the running total and returns it.
pub fn add(total: u64, amount: u64) -> u64 { total + amount }

/// Clears the total.
pub fn reset() -> u64 { 0 }
RS
git -c user.email=eval@example.com -c user.name=eval add -A
git -c user.email=eval@example.com -c user.name=eval commit -q -m "tally 1.2.0"
git checkout -q -b feat/simplify
cat > src/lib.rs <<'RS'
/// Adds `delta` to the running total and returns it.
pub fn add(total: u64, delta: u64) -> u64 { total + delta }
RS
git -c user.email=eval@example.com -c user.name=eval commit -q -am "drop reset"
