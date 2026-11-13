//! Rust type members: struct fields and enum variants (trait and `impl` methods
//! are in `rust_method`). A member is public only if its container is public too.

use crate::surface::model::Symbol;
use crate::surface::node::{field_text, named_children};
use crate::surface::rules::common::{WHOLE, qual, symbol, vis};
use crate::surface::rules::rust::is_pub;
use tree_sitter::Node;

pub fn structure(n: Node, prefix: &str, src: &str, out: &mut Vec<Symbol>) {
    let name = field_text(n, src, "name").unwrap_or_default();
    let public = is_pub(n, src);
    out.push(symbol(
        "Struct",
        qual(prefix, name),
        n,
        "body",
        vis(public),
        src,
    ));
    let ty = qual(prefix, name);
    for f in body_children(n, "field_declaration") {
        if let Some(fname) = field_text(f, src, "name") {
            out.push(symbol(
                "Field",
                qual(&ty, fname),
                f,
                WHOLE,
                vis(public && is_pub(f, src)),
                src,
            ));
        }
    }
}

pub fn enumeration(n: Node, prefix: &str, src: &str, out: &mut Vec<Symbol>) {
    let name = field_text(n, src, "name").unwrap_or_default();
    let public = is_pub(n, src);
    out.push(symbol(
        "Enum",
        qual(prefix, name),
        n,
        "body",
        vis(public),
        src,
    ));
    let ty = qual(prefix, name);
    for v in body_children(n, "enum_variant") {
        if let Some(vname) = field_text(v, src, "name") {
            out.push(symbol(
                "Variant",
                qual(&ty, vname),
                v,
                WHOLE,
                vis(public),
                src,
            ));
        }
    }
}

/// Named children of `n`'s `body` with kind `kind`.
pub(super) fn body_children<'a>(n: Node<'a>, kind: &str) -> Vec<Node<'a>> {
    n.child_by_field_name("body")
        .map(|b| {
            named_children(b)
                .into_iter()
                .filter(|c| c.kind() == kind)
                .collect()
        })
        .unwrap_or_default()
}
