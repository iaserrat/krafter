//! Names bound from request input without an assignment, per language.

use super::{Binding, File, bind, functions};
use crate::cmd::scan::rules::Family;
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::Node;

static PY_ROUTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^@(?:app|router|bp|api)\.\w+\(").expect("py route"));
static GO_BINDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Should)?Bind\w*$|^Decode$").expect("go binder"));
static PHP_SUPERGLOBAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\$_(?:GET|POST|REQUEST|COOKIE|FILES)$").expect("php superglobal")
});
static RS_EXTRACTOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:Query|Json|Path|Form)<").expect("rust extractor"));

/// Go parameter types that are a web framework's request context.
const GO_CONTEXTS: &[&str] = &["*gin.Context", "echo.Context", "*fiber.Ctx"];

/// Python parameter names that precede the request in a framework signature.
const PY_FRAMEWORK: &[&str] = &["self", "cls", "request", "db", "session"];

impl File<'_> {
    /// The bare identifier at `receiver` is a parameter typed as a Go framework request context
    /// in the innermost enclosing function that declares it.
    pub fn is_request_context(&self, receiver: std::ops::Range<usize>) -> bool {
        let root = self.tree.root_node();
        let Some(ident) = root
            .descendant_for_byte_range(receiver.start, receiver.end)
            .filter(|n| n.kind() == "identifier" && n.byte_range() == receiver)
        else {
            return false;
        };
        let name = self.text_of(ident);
        for func in functions(ident) {
            let Some(params) = func.child_by_field_name("parameters") else {
                continue;
            };
            let mut c = params.walk();
            let declared = params
                .named_children(&mut c)
                .find(|p| self.names(*p).iter().any(|n| n == name));
            if let Some(param) = declared {
                return param
                    .child_by_field_name("type")
                    .is_some_and(|t| GO_CONTEXTS.contains(&self.text_of(t)));
            }
        }
        false
    }

    /// Names bound from request input without an assignment: route parameters,
    /// extractors, framework binders, superglobal loops.
    pub(super) fn bindings(&self, scopes: &[Node], visible: &[Node]) -> Vec<Binding> {
        let mut out = Vec::new();
        match self.family {
            Family::Js => {}
            Family::Py => {
                for func in scopes.iter().filter(|n| n.kind() == "function_definition") {
                    let routed = func
                        .parent()
                        .filter(|p| p.kind() == "decorated_definition")
                        .is_some_and(|p| {
                            let mut c = p.walk();
                            p.named_children(&mut c).any(|d| {
                                d.kind() == "decorator" && PY_ROUTE.is_match(self.text_of(d))
                            })
                        });
                    let Some(params) = func.child_by_field_name("parameters").filter(|_| routed)
                    else {
                        continue;
                    };
                    let mut c = params.walk();
                    for param in params.named_children(&mut c) {
                        let name = match param.kind() {
                            "identifier" => Some(param),
                            "typed_parameter" => param.named_child(0),
                            "default_parameter" | "typed_default_parameter" => {
                                param.child_by_field_name("name")
                            }
                            _ => None,
                        };
                        if let Some(name) = name
                            .map(|n| self.text_of(n))
                            .filter(|n| !PY_FRAMEWORK.contains(n))
                        {
                            bind(&mut out, name, "route handler parameter");
                        }
                    }
                }
            }
            Family::Rs => {
                for func in scopes.iter().filter(|n| n.kind() == "function_item") {
                    let Some(params) = func.child_by_field_name("parameters") else {
                        continue;
                    };
                    let mut c = params.walk();
                    for param in params
                        .named_children(&mut c)
                        .filter(|p| p.kind() == "parameter")
                    {
                        let (Some(pattern), Some(ty)) = (
                            param.child_by_field_name("pattern"),
                            param.child_by_field_name("type"),
                        ) else {
                            continue;
                        };
                        if RS_EXTRACTOR.is_match(self.text_of(ty)) {
                            for name in self.names(pattern) {
                                bind(&mut out, &name, self.text_of(ty));
                            }
                        }
                    }
                }
            }
            Family::Go => {
                for call in visible.iter().filter(|n| n.kind() == "call_expression") {
                    let Some(func) = call.child_by_field_name("function") else {
                        continue;
                    };
                    let method = self.text_of(func).rsplit('.').next().unwrap_or_default();
                    let Some(args) = call
                        .child_by_field_name("arguments")
                        .filter(|_| GO_BINDER.is_match(method))
                    else {
                        continue;
                    };
                    let mut c = args.walk();
                    for arg in args
                        .named_children(&mut c)
                        .filter(|a| self.text_of(*a).starts_with('&'))
                    {
                        if let Some(operand) = arg.child_by_field_name("operand") {
                            bind(&mut out, self.text_of(operand), "bound by the framework");
                        }
                    }
                }
            }
            Family::Php => {
                for n in visible {
                    match n.kind() {
                        "foreach_statement" => {
                            let over = n
                                .named_child(0)
                                .map(|o| self.text_of(o))
                                .unwrap_or_default();
                            if let Some(target) =
                                n.named_child(1).filter(|_| PHP_SUPERGLOBAL.is_match(over))
                            {
                                for name in self.names(target) {
                                    bind(&mut out, &name, "foreach over a superglobal");
                                }
                            }
                        }
                        "function_call_expression"
                            if n.child_by_field_name("function")
                                .is_some_and(|f| self.text_of(f) == "parse_str") =>
                        {
                            let target = n
                                .child_by_field_name("arguments")
                                .and_then(|a| a.named_child(1));
                            for name in target.map(|t| self.names(t)).unwrap_or_default() {
                                bind(&mut out, &name, "written by parse_str");
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        out
    }
}
