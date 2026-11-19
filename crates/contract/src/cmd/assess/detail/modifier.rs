//! Words that precede a declared name without being part of it.

pub(super) fn is_modifier(word: &str) -> bool {
    matches!(
        word,
        "pub"
            | "pub(crate)"
            | "public"
            | "private"
            | "protected"
            | "export"
            | "default"
            | "async"
            | "static"
            | "unsafe"
            | "extern"
            | "final"
            | "override"
            | "readonly"
            | "abstract"
            | "declare"
            | "mut"
    )
}
