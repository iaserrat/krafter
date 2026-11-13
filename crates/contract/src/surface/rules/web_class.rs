//! TS/JS class members. A class member is public when its class is exported and
//! it is not `private`/`protected`/`#`-private.

use crate::surface::model::Symbol;
use crate::surface::node::{field_text, named_children, text};
use crate::surface::rules::common::{WHOLE, qual, symbol, vis};
use crate::surface::rules::web_member::body_members;
use tree_sitter::Node;

pub fn class(n: Node, exported: bool, src: &str, out: &mut Vec<Symbol>) {
    let name = field_text(n, src, "name").unwrap_or_default();
    out.push(symbol(
        "Class",
        name.to_string(),
        n,
        "body",
        vis(exported),
        src,
    ));
    for m in body_members(n) {
        match m.kind() {
            "method_definition" => push_member(m, "Method", "body", name, exported, src, out),
            "public_field_definition" | "field_definition" => {
                push_member(m, "Field", WHOLE, name, exported, src, out)
            }
            _ => {}
        }
    }
}

fn push_member(
    m: Node,
    kind: &str,
    body: &str,
    cls: &str,
    exported: bool,
    src: &str,
    out: &mut Vec<Symbol>,
) {
    if let Some(name) = field_text(m, src, "name") {
        let public = exported && !restricted(m, src) && !name.starts_with('#');
        out.push(symbol(kind, qual(cls, name), m, body, vis(public), src));
    }
}

/// A `private`/`protected` accessibility modifier on a class member.
fn restricted(m: Node, src: &str) -> bool {
    named_children(m).iter().any(|c| {
        c.kind() == "accessibility_modifier"
            && matches!(text(*c, src).trim(), "private" | "protected")
    })
}
