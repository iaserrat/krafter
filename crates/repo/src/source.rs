//! The single guarded source reader: skips oversized and binary files (git's
//! NUL heuristic) so generated/vendored blobs never pollute a contract or crash
//! the parser. Used for working-tree reads and, via `guard_bytes`, git blobs.

use std::path::Path;

const MAX_FILE_BYTES: u64 = 1_048_576;
const BINARY_NUL: u8 = 0;
const BINARY_SNIFF_BYTES: usize = 8000;

/// Bytes of the file at `abs`, or None if unreadable, over 1 MiB, or binary
/// (a NUL in the first 8000 bytes). A skip is silent; callers report it.
pub fn read_source(abs: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(abs).ok()?;
    if meta.len() > MAX_FILE_BYTES {
        return None;
    }
    guard_bytes(std::fs::read(abs).ok()?)
}

/// The same guard for bytes already in memory (a git blob): returns them
/// unchanged, or None if over 1 MiB or binary.
pub fn guard_bytes(bytes: Vec<u8>) -> Option<Vec<u8>> {
    if bytes.len() as u64 > MAX_FILE_BYTES || is_binary(&bytes) {
        return None;
    }
    Some(bytes)
}

/// git's heuristic: a NUL in the first BINARY_SNIFF_BYTES means binary.
fn is_binary(bytes: &[u8]) -> bool {
    let n = bytes.len().min(BINARY_SNIFF_BYTES);
    bytes[..n].contains(&BINARY_NUL)
}
