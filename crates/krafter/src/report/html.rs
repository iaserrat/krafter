//! One self-contained HTML file: inline CSS, no network, nothing to load.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Render to `$TMPDIR/krafter/<basename>.html` and return the path.
pub(super) fn render(file: &Path) -> Result<PathBuf> {
    let text = std::fs::read_to_string(file).with_context(|| format!("read {}", file.display()))?;
    let dir = std::env::temp_dir().join("krafter");
    std::fs::create_dir_all(&dir).context("create temp dir")?;
    let name = file
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "report".to_string());
    let out = dir.join(format!("{name}.html"));
    std::fs::write(&out, wrap(&text)).context("write html")?;
    Ok(out)
}

fn wrap(markdown: &str) -> String {
    use pulldown_cmark::{Options, Parser, html as renderer};
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let mut body = String::new();
    renderer::push_html(&mut body, Parser::new_ext(markdown, options));
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>krafter report</title>\n<style>\n{CSS}\n</style>\n</head>\n\
         <body>\n<main>\n{body}</main>\n</body>\n</html>\n"
    )
}

pub(super) const CSS: &str = "\
:root { color-scheme: light dark; --ink: #1b1b1f; --muted: #5c5c66; --line: #d8d8e0; --fail: #a4162a; --warn: #8a5a00; --ok: #1c6b3a; }
@media (prefers-color-scheme: dark) { :root { --ink: #e8e8ee; --muted: #a0a0aa; --line: #33333c; --fail: #ff8a9a; --warn: #e8b45c; --ok: #7bd8a0; } }
body { margin: 0; background: Canvas; color: var(--ink); font: 16px/1.6 ui-sans-serif, system-ui, sans-serif; }
main { max-width: 46rem; margin: 0 auto; padding: 3rem 1.5rem 6rem; }
h1 { font-size: 1.9rem; line-height: 1.2; margin: 0 0 1.5rem; }
h2 { font-size: 1.35rem; margin: 2.5rem 0 .75rem; border-top: 1px solid var(--line); padding-top: 1.25rem; }
h3 { font-size: 1.1rem; margin: 1.75rem 0 .5rem; }
p, li { color: var(--ink); }
small, .muted { color: var(--muted); }
code, pre { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .875em; }
code { background: color-mix(in srgb, currentColor 8%, transparent); padding: .1em .35em; border-radius: 3px; }
pre { background: color-mix(in srgb, currentColor 6%, transparent); padding: 1rem; overflow-x: auto; border-radius: 6px; }
pre code { background: none; padding: 0; }
table { border-collapse: collapse; width: 100%; margin: 1rem 0; font-size: .9375rem; }
th, td { text-align: left; border-bottom: 1px solid var(--line); padding: .45rem .6rem; vertical-align: top; }
th { font-weight: 600; }
blockquote { margin: 1rem 0; padding-left: 1rem; border-left: 3px solid var(--line); color: var(--muted); }
a { color: inherit; }
";

pub(crate) fn open(path: &Path) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = Command::new(opener).arg(path).status();
}
