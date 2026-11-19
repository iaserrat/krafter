//! OpenAPI JSON: paths and their methods, plus component schema fields.

use serde_json::Value;
use std::collections::BTreeMap;

/// The methods an OpenAPI path item may carry; `parameters`, `summary` and
/// vendor extensions are not operations.
const METHODS: &[&str] = &["get", "put", "post", "delete", "patch", "head", "options"];

pub(super) fn read(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return out;
    };
    for (path, item) in root["paths"].as_object().into_iter().flatten() {
        for (method, operation) in item.as_object().into_iter().flatten() {
            if !METHODS.contains(&method.as_str()) {
                continue;
            }
            operations(&mut out, path, method, operation);
            responses(&mut out, path, method, operation);
            parameters(&mut out, path, method, operation);
        }
    }
    components(&mut out, &root);
    out
}

fn operations(out: &mut BTreeMap<String, String>, path: &str, method: &str, operation: &Value) {
    let id = operation["operationId"].as_str().unwrap_or(method);
    out.insert(
        format!("operation {} {path}", method.to_uppercase()),
        format!(
            "{id}: {}",
            operation["summary"].as_str().unwrap_or("no summary")
        ),
    );
}

fn responses(out: &mut BTreeMap<String, String>, path: &str, method: &str, operation: &Value) {
    for (status, response) in operation["responses"].as_object().into_iter().flatten() {
        out.insert(
            format!(
                "response {method} {path} {status}",
                method = method.to_uppercase()
            ),
            response["description"].as_str().unwrap_or("").to_string(),
        );
    }
}

fn parameters(out: &mut BTreeMap<String, String>, path: &str, method: &str, operation: &Value) {
    for parameter in operation["parameters"].as_array().into_iter().flatten() {
        let name = parameter["name"].as_str().unwrap_or("?");
        out.insert(
            format!(
                "parameter {method} {path} {name}",
                method = method.to_uppercase()
            ),
            format!(
                "{} required={}",
                parameter["schema"]["type"].as_str().unwrap_or("any"),
                parameter["required"].as_bool().unwrap_or(false)
            ),
        );
    }
}

fn components(out: &mut BTreeMap<String, String>, root: &Value) {
    for (name, schema) in root["components"]["schemas"]
        .as_object()
        .into_iter()
        .flatten()
    {
        for (field, definition) in schema["properties"].as_object().into_iter().flatten() {
            out.insert(
                format!("field {name}.{field}"),
                definition["type"]
                    .as_str()
                    .or_else(|| definition["$ref"].as_str())
                    .unwrap_or("any")
                    .to_string(),
            );
        }
        for (index, value) in schema["enum"].as_array().into_iter().flatten().enumerate() {
            if let Some(value) = value.as_str() {
                out.insert(format!("enum {name}[{index}]"), value.to_string());
            }
        }
    }
}
