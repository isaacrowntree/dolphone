//! Parts of the docs generated from the code, so they cannot drift from it. Each
//! sits in its page between `<!-- generated:NAME -->` and `<!-- /generated:NAME -->`,
//! and is checked by a test in the crate that owns the facts: the test fails when
//! the page is out of date, and `DOLPHONE_DOCS=write` makes it rewrite the part.

/// Check that `page` (a path from the repository's root) holds `content` between
/// its `name` markers; with `DOLPHONE_DOCS=write` set, put it there instead.
pub fn check(page: &str, name: &str, content: &str) {
    let path = format!("{}/../../{page}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{page}: {e}"));
    let (open, close) = (format!("<!-- generated:{name} -->"), format!("<!-- /generated:{name} -->"));
    let (Some(a), Some(b)) = (text.find(&open), text.find(&close)) else {
        panic!("{page} has no {open} ... {close} for the generated {name}");
    };
    let body = format!("\n{}\n", content.trim_end());
    let updated = format!("{}{open}{body}{}", &text[..a], &text[b..]);
    if std::env::var_os("DOLPHONE_DOCS").is_some_and(|v| v == "write") {
        std::fs::write(&path, updated).unwrap_or_else(|e| panic!("{page}: {e}"));
    } else {
        assert!(
            updated == text,
            "{page}: the generated {name} is out of date: run `DOLPHONE_DOCS=write cargo test --workspace`"
        );
    }
}

/// A table cell: one line, with `|` escaped.
pub fn cell(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").replace('|', "\\|")
}
