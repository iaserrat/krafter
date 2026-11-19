//! Paths the static rules skip: generated code, vendored code, and tests.

/// Vendored, bundled and generated code is not this repository's attack surface:
/// a finding there is the dependency's, reported with the wrong owner.
pub fn is_generated_path(path: &str) -> bool {
    [
        "node_modules/",
        "vendor/",
        "/vendor/",
        "/dist/",
        "/build/",
        "target/",
        "/target/",
        ".min.js",
        ".min.ts",
        ".bundle.js",
        ".generated.",
        "third_party/",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}

/// Test and fixture code is not the shipped attack surface.
pub fn is_test_path(path: &str) -> bool {
    [
        "/tests/",
        "/test/",
        "_test.go",
        "tests.rs",
        ".test.js",
        ".test.ts",
        ".spec.js",
        ".spec.ts",
        "/fixtures/",
        "__tests__",
        "/examples/",
        "/benches/",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}
