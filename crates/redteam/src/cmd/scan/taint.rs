//! Reachability from the syntax tree: does the sink's statement read a variable
//! that took request input in a function enclosing it? Function-local, lexical.

use super::rules::{Family, Lang};
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Tree};

/// Characters of an assignment's right-hand side kept as evidence.
const EVIDENCE_CHARS: usize = 80;

/// Encoding and validation calls that end the flow. Deliberately short: a call
/// that merely looks safe (escape, sanitize) is not on the list for SQL.
static SANITIZER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"basename\(|secure_filename\(|filepath\.Base\(|canonicalize\(|parseInt\(|parse::<|\bint\(|Number\(|uuid::Uuid::new_v4|as_str\(\)\.parse").expect("sanitizer pattern")
});

/// A validation between the input and the sink that names the same variable —
/// a host allowlist, a scheme check, a URL parse compared against a constant.
static GUARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"new URL\(|allowlist|is_safe_url|url_has_allowed_hostname|isAllowed|allowedHosts|allowed_hosts|\.host\s*===?|startsWith\(\s*['\"](?:https?:)?//|validate_url|is_allowed|assert_(?:host|url)|\.test\(|\.match\("#).expect("guard pattern")
});

/// Node kinds that open a function scope, across the five grammars.
const FUNCTIONS: &[&str] = &[
    "function_declaration",
    "generator_function_declaration",
    "function_expression",
    "arrow_function",
    "method_definition",
    "function_definition",
    "lambda",
    "method_declaration",
    "func_literal",
    "function_item",
    "closure_expression",
    "anonymous_function",
];

/// Node kinds whose children are statements: a sink's statement stops below one.
const CONTAINERS: &[&str] = &[
    "program",
    "module",
    "source_file",
    "statement_block",
    "block",
    "statement_list",
    "compound_statement",
    "declaration_list",
    "class_body",
    "switch_case",
    "switch_default",
    "case_statement",
    "default_statement",
    "expression_case",
    "default_case",
    "type_case",
    "communication_case",
    "match_arm",
];

/// The target and value fields of an assignment node kind, across the grammars.
fn assignment_fields(kind: &str) -> Option<[&'static str; 2]> {
    match kind {
        "variable_declarator" | "var_spec" => Some(["name", "value"]),
        "let_declaration" => Some(["pattern", "value"]),
        "assignment_expression"
        | "augmented_assignment_expression"
        | "assignment"
        | "augmented_assignment"
        | "short_var_declaration"
        | "assignment_statement" => Some(["left", "right"]),
        _ => None,
    }
}

/// Node kinds that are a bound name themselves.
const NAMES: &[&str] = &[
    "identifier",
    "shorthand_property_identifier_pattern",
    "shorthand_field_identifier",
];
/// Targets kept whole: `obj.prop = input` taints `obj.prop`.
const PLACES: &[&str] = &[
    "member_expression",
    "subscript_expression",
    "attribute",
    "subscript",
    "selector_expression",
    "index_expression",
    "field_expression",
];

#[derive(Debug, PartialEq)]
pub struct Flow {
    /// How each tainted name the sink reads got its taint, as `name = expr`.
    pub via: Vec<String>,
    /// The sink's own statement reads a source; `via` is then empty.
    pub direct: bool,
}

/// One name bound from an expression, with the expression as evidence.
struct Binding {
    name: String,
    from: String,
}

/// A parsed source file and the request-input patterns of its language.
pub struct File<'a> {
    text: &'a str,
    tree: Tree,
    family: Family,
    sources: Vec<Regex>,
}

impl<'a> File<'a> {
    pub fn parse(path: &str, text: &'a str, lang: &Lang) -> Self {
        let grammar: tree_sitter::Language = match lang.family {
            Family::Js if path.ends_with(".ts") => {
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
            }
            Family::Js if path.ends_with(".tsx") => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Family::Js => tree_sitter_javascript::LANGUAGE.into(),
            Family::Py => tree_sitter_python::LANGUAGE.into(),
            Family::Go => tree_sitter_go::LANGUAGE.into(),
            // Files open a `<?php` tag and may mix in HTML; a bare snippet is all PHP.
            Family::Php if text.contains("<?") => tree_sitter_php::LANGUAGE_PHP.into(),
            Family::Php => tree_sitter_php::LANGUAGE_PHP_ONLY.into(),
            Family::Rs => tree_sitter_rust::LANGUAGE.into(),
        };
        let mut parser = Parser::new();
        parser
            .set_language(&grammar)
            .expect("grammar matches the linked tree-sitter");
        // A parse only fails without a language or on cancellation; neither applies.
        let tree = parser.parse(text, None).expect("parse");
        let sources = lang
            .sources
            .iter()
            .map(|p| Regex::new(p).expect("source pattern"))
            .collect();
        File {
            text,
            tree,
            family: lang.family,
            sources,
        }
    }

    /// The text of the statement holding the byte at `at`.
    pub fn statement(&self, at: usize) -> &'a str {
        self.text_of(self.statement_node(at))
    }

    /// The flow into the sink at byte offset `at`, or None when no source reaches `reads` (default:
    /// the sink's statement). An assignment whose right-hand side matches `safe` passes no taint.
    pub fn flow(&self, at: usize, reads: Option<&str>, safe: Option<&Regex>) -> Option<Flow> {
        let stmt = self.statement_node(at);
        let statement = reads.unwrap_or(self.text_of(stmt));
        if SANITIZER.is_match(statement) {
            return None;
        }
        let scopes = functions(stmt);
        let end = stmt.start_byte();
        let visible = self.visible(&scopes, end);
        // Statements the sink can see, cut at the sink: where a guard may sit.
        let before: Vec<String> = visible
            .iter()
            .filter(|n| n.parent().is_some_and(|p| CONTAINERS.contains(&p.kind())))
            .map(|n| self.scope_text(*n, &scopes, end))
            .collect();
        let guarded = |needle: &str| {
            before
                .iter()
                .flat_map(|t| t.lines())
                .any(|l| GUARD.is_match(l) && l.contains(needle))
        };
        let inline: Vec<&str> = self
            .sources
            .iter()
            .filter_map(|re| re.find(statement).map(|m| m.as_str()))
            .collect();
        if !inline.is_empty() {
            return (!inline.iter().any(|t| guarded(t))).then_some(Flow {
                via: Vec::new(),
                direct: true,
            });
        }
        let mut chain = self.bindings(&scopes, &visible);
        let assigned: Vec<Binding> = visible.iter().flat_map(|n| self.assignment(*n)).collect();
        let clean = |rhs: &str| !SANITIZER.is_match(rhs) && !safe.is_some_and(|s| s.is_match(rhs));
        for a in &assigned {
            if clean(&a.from) && self.sources.iter().any(|re| re.is_match(&a.from)) {
                bind(&mut chain, &a.name, &a.from);
            }
        }
        // Follow tainted names forward until nothing new is reached.
        let mut grew = true;
        while grew {
            grew = false;
            for a in &assigned {
                if chain.iter().any(|b| b.name == a.name) || !clean(&a.from) {
                    continue;
                }
                let source = chain.iter().find(|b| contains_word(&a.from, &b.name));
                if let Some(source) = source.map(|b| b.name.clone()) {
                    bind(&mut chain, &a.name, &format!("{} (from {source})", a.from));
                    grew = true;
                }
            }
        }
        let reached: Vec<String> = chain
            .iter()
            .map(|b| b.name.clone())
            .filter(|v| contains_word(statement, v) && !guarded(v))
            .collect();
        (!reached.is_empty()).then(|| Flow {
            via: evidence(&reached, &chain),
            direct: false,
        })
    }

    /// The text of `n` up to `end`, without the bodies of functions outside `scopes`.
    fn scope_text(&self, n: Node, scopes: &[Node], end: usize) -> String {
        let mut out = String::new();
        let mut from = n.start_byte();
        let mut stack = vec![n];
        let mut cut: Vec<std::ops::Range<usize>> = Vec::new();
        while let Some(c) = stack.pop() {
            if FUNCTIONS.contains(&c.kind()) && !scopes.iter().any(|s| s.id() == c.id()) {
                cut.push(c.byte_range());
                continue;
            }
            let mut cursor = c.walk();
            stack.extend(c.named_children(&mut cursor));
        }
        cut.sort_by_key(|r| r.start);
        let stop = n.end_byte().min(end);
        for r in cut.into_iter().filter(|r| r.start < stop) {
            out.push_str(&self.text[from.min(r.start)..r.start]);
            from = from.max(r.end);
        }
        out.push_str(&self.text[from.min(stop)..stop]);
        out
    }

    fn text_of(&self, n: Node) -> &'a str {
        &self.text[n.byte_range()]
    }

    fn statement_node(&self, at: usize) -> Node<'_> {
        let root = self.tree.root_node();
        let mut n = root.descendant_for_byte_range(at, at).unwrap_or(root);
        while let Some(p) = n.parent() {
            if CONTAINERS.contains(&p.kind()) || FUNCTIONS.contains(&p.kind()) {
                break;
            }
            n = p;
        }
        n
    }

    /// Nodes before `end` whose nearest function is one of `scopes`, or that sit
    /// at the top level when the sink does: what the sink can lexically see.
    fn visible<'t>(&'t self, scopes: &[Node<'t>], end: usize) -> Vec<Node<'t>> {
        let top = scopes.last().copied().unwrap_or(self.tree.root_node());
        let mut out = Vec::new();
        let mut stack = vec![top];
        while let Some(n) = stack.pop() {
            if n.start_byte() >= end {
                continue;
            }
            let owner = functions(n).first().map(Node::id);
            let seen = match owner {
                Some(id) => scopes.iter().any(|s| s.id() == id),
                None => scopes.is_empty(),
            };
            if seen {
                out.push(n);
            }
            let mut cursor = n.walk();
            stack.extend(n.named_children(&mut cursor));
        }
        out.sort_by_key(Node::start_byte);
        out
    }

    /// Names that `n` assigns, each with the assigned expression.
    fn assignment(&self, n: Node) -> Vec<Binding> {
        let Some([target, value]) = assignment_fields(n.kind()) else {
            return Vec::new();
        };
        let (Some(target), Some(value)) =
            (n.child_by_field_name(target), n.child_by_field_name(value))
        else {
            return Vec::new();
        };
        let from = self
            .text_of(value)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        self.names(target)
            .into_iter()
            .map(|name| Binding {
                name,
                from: from.clone(),
            })
            .collect()
    }

    /// The names a target or pattern binds; type names inside a pattern are skipped.
    fn names(&self, n: Node) -> Vec<String> {
        if NAMES.contains(&n.kind()) || PLACES.contains(&n.kind()) {
            return vec![self.text_of(n).to_string()];
        }
        if n.kind() == "variable_name" {
            return vec![self.text_of(n).trim_start_matches('$').to_string()];
        }
        let mut out = Vec::new();
        for i in 0..n.named_child_count() {
            let Some(child) = n.named_child(i) else {
                continue;
            };
            if n.field_name_for_named_child(i as u32) == Some("type") {
                continue;
            }
            out.extend(self.names(child));
        }
        out
    }
}

/// The functions enclosing `n`, innermost first.
fn functions(n: Node) -> Vec<Node> {
    let mut out = Vec::new();
    let mut cur = n.parent();
    while let Some(p) = cur {
        if FUNCTIONS.contains(&p.kind()) {
            out.push(p);
        }
        cur = p.parent();
    }
    out
}

/// Add one binding, ignoring blanks, `_` and repeats.
fn bind(out: &mut Vec<Binding>, name: &str, from: &str) {
    let name = name.trim();
    if name.is_empty() || name == "_" || out.iter().any(|b| b.name == name) {
        return;
    }
    out.push(Binding {
        name: name.to_string(),
        from: from.chars().take(EVIDENCE_CHARS).collect(),
    });
}

/// The chain back from the names the sink reads to where the input entered, so
/// the evidence reads `id = req.query.id`, not only the last hop.
fn evidence(reached: &[String], chain: &[Binding]) -> Vec<String> {
    let mut named: Vec<&str> = reached.iter().map(String::as_str).collect();
    let mut grew = true;
    while grew {
        grew = false;
        for b in chain {
            let referenced = chain
                .iter()
                .any(|o| named.contains(&o.name.as_str()) && contains_word(&o.from, &b.name));
            if !named.contains(&b.name.as_str()) && referenced {
                named.push(&b.name);
                grew = true;
            }
        }
    }
    chain
        .iter()
        .filter(|b| named.contains(&b.name.as_str()))
        .map(|b| format!("{} = {}", b.name, b.from))
        .collect()
}

/// `needle` occurs in `haystack` with no identifier character on either side.
fn contains_word(haystack: &str, needle: &str) -> bool {
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = haystack.as_bytes();
    haystack.match_indices(needle).any(|(start, _)| {
        let end = start + needle.len();
        (start == 0 || !is_word(bytes[start - 1])) && (end >= bytes.len() || !is_word(bytes[end]))
    })
}

mod bindings;

#[cfg(test)]
mod tests;
