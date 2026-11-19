//! One JSON document per command on stdout, progress on stderr — the only
//! output convention the skills and hooks depend on.

/// Print `v` as pretty JSON on one line group; a serialization failure is
/// impossible for the documents this binary builds, and falls back to compact.
pub fn emit(v: &serde_json::Value) {
    let text = format!(
        "{}\n",
        serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string())
    );
    // A reader that closes the pipe early is not an error worth a panic.
    let _ = std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes());
}
