use super::request;

#[test]
fn introspection_query_is_valid_graphql() {
    assert!(request::INTROSPECTION_QUERY.contains("__schema"));
    assert!(request::INTROSPECTION_QUERY.starts_with("query"));
}
