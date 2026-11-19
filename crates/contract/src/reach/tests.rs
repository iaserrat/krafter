use super::compute;

#[test]
fn a_pub_item_in_a_private_module_is_not_public() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("Cargo.toml"), "[package]\nname = \"t\"\n").unwrap();
    std::fs::write(repo.join("src/lib.rs"), "pub mod open;\nmod hidden;\n").unwrap();
    std::fs::write(repo.join("src/open.rs"), "pub fn visible() {}\n").unwrap();
    std::fs::write(repo.join("src/hidden.rs"), "pub fn secret() {}\n").unwrap();
    let reach = compute(repo);
    assert!(reach.is_public("src/open.rs", "visible"));
    assert!(!reach.is_public("src/hidden.rs", "secret"));
    assert!(reach.via("src/open.rs").is_some());
}

#[test]
fn a_barrel_file_exports_what_it_re_exports() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("package.json"),
        r#"{"name":"t","main":"src/index.ts"}"#,
    )
    .unwrap();
    std::fs::write(repo.join("src/index.ts"), "export * from \"./api\";\n").unwrap();
    std::fs::write(repo.join("src/api.ts"), "export function get() {}\n").unwrap();
    std::fs::write(
        repo.join("src/internal.ts"),
        "export function helper() {}\n",
    )
    .unwrap();
    let reach = compute(repo);
    assert!(reach.is_public("src/api.ts", "get"));
    assert!(!reach.is_public("src/internal.ts", "helper"));
}

#[test]
fn without_an_export_chain_nothing_is_hidden() {
    let dir = tempfile::tempdir().unwrap();
    let reach = compute(dir.path());
    assert!(!reach.known);
    assert!(reach.is_public("whatever.rs", "anything"));
}
