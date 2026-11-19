//! A declaration's caller-facing shape: parameters, generics, return type, async
//! and modifiers, read from the printed signature.

/// The pieces of a declaration that describe its caller-facing shape.
pub(super) struct Shape {
    pub params: Vec<Param>,
    pub generics: String,
    pub returns: Option<String>,
    pub is_async: bool,
    pub modifiers: String,
}

#[derive(PartialEq, Eq, Clone)]
pub(super) struct Param {
    pub name: String,
    pub ty: String,
    /// A default, a `?` marker, or an optional wrapper: callers may omit it.
    pub optional: bool,
}

pub(super) fn parse(signature: &str, lang: &str) -> Option<Shape> {
    let text = signature.split_whitespace().collect::<Vec<_>>().join(" ");
    let open = text
        .char_indices()
        .find(|(_, c)| *c == '(')
        .map(|(i, _)| i)?;
    let close = closing(&text, open)?;
    let head = &text[..open];
    let (generics, head) = match head.rfind('<') {
        Some(at) => (head[at..].to_string(), &head[..at]),
        None => (String::new(), head),
    };
    let found = modifiers(head);
    let returns = text[close + 1..]
        .trim()
        .trim_start_matches(['-', '>', ':', ' '])
        .split(['{', '='])
        .next()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty());
    Some(Shape {
        params: super::params::of(&text[open + 1..close], lang),
        generics,
        returns,
        is_async: found.contains("async"),
        modifiers: found,
    })
}

/// The visibility and modifier words at the head of a declaration.
fn modifiers(head: &str) -> String {
    let mut words = Vec::new();
    let mut rest = head.trim();
    while let Some((word, tail)) = rest.split_once(' ') {
        if !super::modifier::is_modifier(word) {
            break;
        }
        words.push(word);
        rest = tail.trim_start();
    }
    words.join(" ")
}
/// Index of the `)` that matches the `(` at `open`.
fn closing(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text.char_indices().skip(open) {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}
