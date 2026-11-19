//! Recognising a call site in one line of source: a whole-word mention, what
//! kind of use it is, and whether the file can resolve the name.

/// Syntax that imports a name, in the languages the surface engine reads.
const IMPORT_SYNTAX: &[&str] = &[
    "use ", "import ", "from ", "pub use ", "export ", "require(", "include ",
];

/// Keywords a declaration line opens with.
const DECLARATIONS: &[&str] = &[
    "fn ",
    "def ",
    "func ",
    "function ",
    "class ",
    "struct ",
    "enum ",
    "trait ",
    "interface ",
    "type ",
    "const ",
    "let ",
    "var ",
    "impl ",
];

/// Whole-word mention: `total` matches in `total(`, `.total`, `total:`, not in
/// `subtotal`.
pub(super) fn mentions(line: &str, name: &str) -> bool {
    let bytes = line.as_bytes();
    let mut from = 0;
    while let Some(at) = line[from..].find(name) {
        let start = from + at;
        let end = start + name.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok =
            end == line.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

pub(super) fn kind_of(line: &str, name: &str) -> &'static str {
    let trimmed = line.trim_start();
    if IMPORT_SYNTAX
        .iter()
        .any(|p| trimmed.starts_with(p) || trimmed.contains(p))
    {
        return "import";
    }
    if trimmed.starts_with("impl ") || trimmed.contains(" extends ") {
        return "impl";
    }
    let typed = trimmed.contains(": ");
    let before = line.split(name).next().unwrap_or_default();
    if typed && (before.contains(':') || before.trim_end().ends_with("->")) {
        return "type_use";
    }
    "call"
}

pub(super) fn imports_name(text: &str, name: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim_start();
        let is_import = IMPORT_SYNTAX.iter().any(|p| trimmed.contains(p));
        is_import && mentions(line, name)
    })
}

/// A declaration of `name`: the keyword and the name on one line, in any of the
/// three shapes `name(`, `name:` or `name `.
pub(super) fn declares_symbol(text: &str, name: &str) -> bool {
    let call = format!("{name}(");
    let field = format!("{name}:");
    let word = format!("{name} ");
    text.lines().any(|line| {
        let declaration = DECLARATIONS.iter().any(|k| line.trim_start().contains(k));
        declaration
            && (mentions(line, name) && line.contains(&call)
                || line.contains(&field)
                || line.contains(&word))
    })
}
