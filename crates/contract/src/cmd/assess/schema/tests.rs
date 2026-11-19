use super::{Wire, classify, compare};

#[test]
fn wire_files_are_recognised_and_yaml_is_honestly_unmeasured() {
    assert!(matches!(classify("api.proto"), Wire::Measurable));
    assert!(matches!(classify("schema.graphql"), Wire::Measurable));
    assert!(matches!(classify("openapi.json"), Wire::Measurable));
    assert!(matches!(classify("openapi.yaml"), Wire::Unmeasured(_)));
    assert!(matches!(classify("src/main.rs"), Wire::NotWire));
}

#[test]
fn a_removed_graphql_field_is_a_breaking_candidate() {
    let before = "type User {\n  id: ID!\n  email: String!\n}\n";
    let after = "type User {\n  id: ID!\n}\n";
    let found = compare("schema.graphql", before, after);
    let removed = found
        .iter()
        .find(|c| c.symbol == "User.email")
        .expect("removed field");
    assert_eq!(removed.reason.code(), "REMOVED");
    assert!(removed.breaking);
}

#[test]
fn an_openapi_operation_and_field_removal_are_reported() {
    let before = r#"{"openapi":"3.0.0","paths":{"/users":{"get":{"responses":{"200":{"description":"ok"}}}}},"components":{"schemas":{"User":{"properties":{"id":{"type":"string"},"email":{"type":"string"}}}}}}"#;
    let after = r#"{"openapi":"3.0.0","paths":{},"components":{"schemas":{"User":{"properties":{"id":{"type":"string"}}}}}}"#;
    let found = compare("openapi.json", before, after);
    assert!(found.iter().any(|c| c.symbol.contains("/users")));
    assert!(found.iter().any(|c| c.symbol == "User.email"));
    assert!(
        found
            .iter()
            .all(|c| c.kind == "operation" || c.kind == "field" || c.kind == "response")
    );
}

#[test]
fn a_changed_protobuf_field_type_is_a_signature_change() {
    let before = "message User {\n  int32 id = 1;\n}\n";
    let after = "message User {\n  int64 id = 1;\n}\n";
    let found = compare("api.proto", before, after);
    let changed = found
        .iter()
        .find(|c| c.symbol == "User.id")
        .expect("changed field");
    assert_eq!(changed.reason.code(), "SIGNATURE_CHANGED");
}
