//! Extensions of languages the static rules do not read, so a changed file in
//! one of them is reported unmeasured instead of silently skipped.

/// Source languages with no rule table: a changed file in one of these is
/// reported as unmeasured rather than silently skipped.
pub const UNSUPPORTED_CODE_EXTS: &[&str] = &[
    "swift", "java", "kt", "kts", "rb", "cs", "scala", "ex", "exs", "lua", "dart", "c", "h", "cc",
    "cpp", "hpp", "m", "mm", "vue", "svelte",
];
