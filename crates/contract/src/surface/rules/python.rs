//! Python contract rules. Public = a name with no leading underscore (the
//! language convention). Captures module functions and classes; methods and
//! annotated class attributes are in `python_member`. Decorated definitions are
//! unwrapped so the function/class underneath is seen (the decorator lines are
//! read by the deprecation scan).

use crate::surface::model::Symbol;
use crate::surface::node::{field_text, named_children};
use crate::surface::rules::common::{qual, symbol, vis};
use crate::surface::rules::python_member as member;
use tree_sitter::Node;

pub fn symbols(root: Node, src: &str) -> Vec<Symbol> {
    let mut out = Vec::new();
    for child in named_children(root) {
        item(child, "", src, &mut out);
    }
    out
}

fn item(node: Node, prefix: &str, src: &str, out: &mut Vec<Symbol>) {
    let n = unwrap(node);
    match n.kind() {
        "function_definition" => {
            let name = field_text(n, src, "name").unwrap_or_default();
            let kind = if prefix.is_empty() {
                "Function"
            } else {
                "Method"
            };
            out.push(symbol(
                kind,
                qual(prefix, name),
                n,
                "body",
                vis(public(name)),
                src,
            ));
        }
        "class_definition" => {
            let name = field_text(n, src, "name").unwrap_or_default();
            out.push(symbol(
                "Class",
                qual(prefix, name),
                n,
                "body",
                vis(public(name)),
                src,
            ));
            let cq = qual(prefix, name);
            for m in member::body_members(n) {
                member::member(m, &cq, public(name), src, out);
            }
        }
        _ => {}
    }
}

pub(super) fn unwrap(n: Node) -> Node {
    if n.kind() == "decorated_definition" {
        n.child_by_field_name("definition").unwrap_or(n)
    } else {
        n
    }
}

pub(super) fn public(name: &str) -> bool {
    !name.starts_with('_')
}
