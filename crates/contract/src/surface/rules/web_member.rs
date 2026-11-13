//! TS/JS interface and enum members, public when their container is exported.
//! Class members are in `web_class`.

use crate::surface::model::Symbol;
use crate::surface::node::{field_text, named_children, text};
use crate::surface::rules::common::{WHOLE, qual, symbol, vis};
use tree_sitter::Node;

pub fn interface(n: Node, exported: bool, src: &str, out: &mut Vec<Symbol>) {
    let name = field_text(n, src, "name").unwrap_or_default();
    out.push(symbol(
        "Interface",
        name.to_string(),
        n,
        "body",
        vis(exported),
        src,
    ));
    for m in body_members(n) {
        if matches!(m.kind(), "property_signature" | "method_signature")
            && let Some(mname) = field_text(m, src, "name")
        {
            out.push(symbol(
                "Member",
                qual(name, mname),
                m,
                WHOLE,
                vis(exported),
                src,
            ));
        }
    }
}

pub fn enumeration(n: Node, exported: bool, src: &str, out: &mut Vec<Symbol>) {
    let name = field_text(n, src, "name").unwrap_or_default();
    out.push(symbol(
        "Enum",
        name.to_string(),
        n,
        "body",
        vis(exported),
        src,
    ));
    for m in body_members(n) {
        let vname = field_text(m, src, "name").or(if m.kind() == "property_identifier" {
            Some(text(m, src))
        } else {
            None
        });
        if let Some(vn) = vname {
            out.push(symbol(
                "Variant",
                qual(name, vn),
                m,
                WHOLE,
                vis(exported),
                src,
            ));
        }
    }
}

/// Named children of the container's `body`.
pub(super) fn body_members(n: Node) -> Vec<Node> {
    n.child_by_field_name("body")
        .map(named_children)
        .unwrap_or_default()
}
