//! `krafter report`: where a skill writes its Markdown, and the HTML a reader gets.

mod common;

use common::seeded;

#[test]
fn the_path_is_dated_branch_scoped_and_ignored_by_git() {
    let repo = seeded();
    let out = repo.run(&["report", "path", "quality"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let printed = out.stdout.trim();
    assert!(repo.exists(".krafter/reports"));
    let name = printed.rsplit('/').next().expect("a file name");
    assert!(name.starts_with("quality-main-"), "{printed}");
    assert!(name.ends_with(".md"), "{printed}");
    let date = name
        .trim_start_matches("quality-main-")
        .trim_end_matches(".md");
    assert_eq!(date.len(), 10, "YYYY-MM-DD in {printed}");
    assert!(
        printed.contains(&repo.dir.path().to_string_lossy().to_string()),
        "the path is inside the repo: {printed}"
    );
    assert_eq!(repo.read(".krafter/.gitignore").trim(), "reports/");
}

#[test]
fn a_branch_name_with_a_slash_stays_one_file_name() {
    let repo = seeded();
    common::git(repo.dir.path(), &["checkout", "-q", "-b", "feat/x"]);
    let out = repo.run(&["report", "path", "contract"]);
    assert!(out.stdout.contains("contract-feat-x-"), "{}", out.stdout);
}

#[test]
fn render_writes_one_self_contained_html_file_and_prints_its_path() {
    let repo = seeded();
    repo.write(
        ".krafter/reports/r.md",
        "# krafter report\n\n| item | value |\n|---|---|\n| gate | fail |\n",
    );
    let out = repo.run(&["report", "render", ".krafter/reports/r.md"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let path = out.stdout.trim().to_string();
    let html = std::fs::read_to_string(&path).unwrap();
    assert!(html.starts_with("<!doctype html>"), "{html}");
    assert!(html.contains("<table>"), "tables are rendered: {html}");
    assert!(html.contains("krafter report"));
    assert!(!html.contains("http://"), "no network in the file: {html}");
    assert!(html.contains("<style>"), "styles are inline: {html}");
}

#[test]
fn a_missing_report_is_an_error_with_the_path_in_it() {
    let repo = seeded();
    let out = repo.run(&["report", "render", ".krafter/reports/missing.md"]);
    assert_ne!(out.code, 0);
    assert!(out.stderr.contains("missing.md"), "{}", out.stderr);
}
