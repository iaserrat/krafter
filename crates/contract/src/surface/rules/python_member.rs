//! Python class members: methods and annotated attributes. A member is public
//! only if its class is public too.

use crate::surface::model::Symbol;
use crate::surface::node::{field_text, named_children};
use crate::surface::rules::common::{WHOLE, qual, symbol, vis};
use crate::surface::rules::python::{public, unwrap};
use tree_sitter::Node;

pub fn member(node: Node, cq: &str, cls_public: bool, src: &str, out: &mut Vec<Symbol>) {
    let n = unwrap(node);
    if n.kind() == "function_definition" {
        let name = field_text(n, src, "name").unwrap_or_default();
        out.push(symbol(
            "Method",
            qual(cq, name),
            n,
            "body",
            vis(cls_public && public(name)),
            src,
        ));
    } else if n.kind() == "expression_statement" {
        attribute(n, cq, cls_public, src, out);
    }
}

/// A typed class attribute (`name: Type [= ...]`) — part of the data contract.
fn attribute(stmt: Node, cq: &str, cls_public: bool, src: &str, out: &mut Vec<Symbol>) {
    for a in named_children(stmt) {
        if a.kind() == "assignment"
            && a.child_by_field_name("type").is_some()
            && let Some(name) = field_text(a, src, "left")
        {
            let body = if a.child_by_field_name("right").is_some() {
                "right"
            } else {
                WHOLE
            };
            out.push(symbol(
                "Field",
                qual(cq, name),
                a,
                body,
                vis(cls_public && public(name)),
                src,
            ));
        }
    }
}

/// Named children of the class `body`.
pub fn body_members(n: Node) -> Vec<Node> {
    n.child_by_field_name("body")
        .map(named_children)
        .unwrap_or_default()
}
