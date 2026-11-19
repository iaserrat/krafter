//! What a parameter type means per language: whether it is optional, and
//! whether it is dynamic enough that any value passes.

/// A parameter type that accepts anything: adding it cannot break a caller.
pub(super) fn optional(ty: &str, lang: &str) -> bool {
    let ty = ty.trim();
    match lang {
        "typescript" | "javascript" => {
            ty.contains('?') || ty.contains("undefined") || ty == "any" || ty.contains("null")
        }
        "python" => {
            ty.contains("Optional") || ty.contains("= None") || ty.contains("=None") || ty == "Any"
        }
        "go" => ty.starts_with("..."),
        _ => ty.starts_with("Option<"),
    }
}

/// A dynamically typed parameter: widening to one accepts more, narrowing to a
/// concrete type accepts less.
pub(super) fn dynamic(ty: &str, lang: &str) -> bool {
    let ty = ty.trim();
    match lang {
        "typescript" | "javascript" => ty == "any" || ty == "unknown",
        "python" => ty == "Any" || ty.is_empty() || ty == "object",
        _ => false,
    }
}
