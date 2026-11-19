//! Which changed files carry a wire contract, and which of those can be read.

const UNMEASURED_YAML: &str = "OpenAPI YAML needs a YAML parser, which this build does not carry";

/// A wire-contract file in the change, and whether it can be diffed.
pub enum Wire {
    Measurable,
    Unmeasured(&'static str),
    NotWire,
}

pub fn classify(path: &str) -> Wire {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".graphql") || lower.ends_with(".gql") || lower.ends_with(".proto") {
        return Wire::Measurable;
    }
    if looks_like_openapi(path) {
        return if lower.ends_with(".json") {
            Wire::Measurable
        } else {
            Wire::Unmeasured(UNMEASURED_YAML)
        };
    }
    Wire::NotWire
}

/// A file only counts when its name says it describes a wire contract.
fn looks_like_openapi(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or(&lower);
    ["openapi", "swagger", "spec"]
        .iter()
        .any(|hint| name.contains(hint))
}
