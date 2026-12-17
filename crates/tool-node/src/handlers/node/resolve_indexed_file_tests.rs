// codechi:test rit
use ::shared::FileRecord;
use ::shared::Language;
use ::tool_support::project::test_project::file_record;

use super::resolve_indexed_file::resolve_indexed_file;

fn files() -> Vec<FileRecord> {
    [
        "src/commands/mod.rs",
        "src/core/mod.rs",
        "src/main.rs",
        "docs/Main.md:12",
    ]
    .iter()
    .map(|p| file_record(p, Language::Rust, 1))
    .collect()
}

fn found(arg: &str) -> Option<String> {
    resolve_indexed_file(&files(), arg).file.map(|f| f.path)
}

#[test]
fn large_suffix_start_is_rounded_as_js_number() {
    let lookup = resolve_indexed_file(&files(), "src/main.rs:9007199254740993");
    assert_eq!(lookup.start, Some(9007199254740992.0));
}

#[test]
fn infinite_suffix_end_saturates_count() {
    let lookup = resolve_indexed_file(&files(), &format!("src/main.rs:2-{}", "9".repeat(400)));
    assert_eq!(lookup.start, Some(2.0));
    assert_eq!(lookup.count, Some(usize::MAX));
}

#[test]
fn infinite_suffix_start_is_absent() {
    let lookup = resolve_indexed_file(&files(), &format!("src/main.rs:{}", "9".repeat(400)));
    assert!(lookup.file.is_some());
    assert_eq!(lookup.start, None);
}

#[test]
fn a_path_resolves_exactly_by_suffix_or_by_substring_ignoring_case() {
    assert_eq!(found("src/main.rs").as_deref(), Some("src/main.rs"));
    assert_eq!(found("./SRC/Main.rs").as_deref(), Some("src/main.rs"));
    assert_eq!(
        found("commands/mod.rs").as_deref(),
        Some("src/commands/mod.rs")
    );
    assert_eq!(found("ands/mo").as_deref(), Some("src/commands/mod.rs"));
    let ambiguous = resolve_indexed_file(&files(), "mod.rs");
    assert!(ambiguous.file.is_none());
    assert_eq!(ambiguous.candidates.len(), 2);
    assert!(found("nothing.rs").is_none());
}

#[test]
fn a_line_suffix_is_read_off_only_when_the_literal_spelling_finds_nothing() {
    let ranged = resolve_indexed_file(&files(), "src/main.rs:12-40");
    assert_eq!(ranged.file.map(|f| f.path).as_deref(), Some("src/main.rs"));
    assert_eq!(
        (ranged.shown.as_str(), ranged.start, ranged.count),
        ("src/main.rs", Some(12.0), Some(29))
    );
    let short_range = resolve_indexed_file(&files(), "main.rs#L12-14");
    assert_eq!((short_range.start, short_range.count), (Some(12.0), Some(3)));
    let zero = resolve_indexed_file(&files(), "main.rs:0");
    assert_eq!((zero.start, zero.count), (None, None));
    for malformed in [
        "main.rs:12-L14",
        "main.rs#L12-L",
        "main.rs:12-",
        "main.rs#l12",
    ] {
        assert!(
            resolve_indexed_file(&files(), malformed).file.is_none(),
            "{malformed}"
        );
    }
    let anchor = resolve_indexed_file(&files(), "main.rs#L88");
    assert_eq!((anchor.start, anchor.count), (Some(88.0), None));
    let github = resolve_indexed_file(&files(), "main.rs#L12-L14");
    assert_eq!((github.start, github.count), (Some(12.0), Some(3)));
    let backwards = resolve_indexed_file(&files(), "main.rs:40-12");
    assert_eq!((backwards.start, backwards.count), (Some(40.0), None));
    // A file whose own name ends like a suffix is found as it is.
    let literal = resolve_indexed_file(&files(), "docs/Main.md:12");
    assert_eq!(
        (literal.file.map(|f| f.path).as_deref(), literal.start),
        (Some("docs/Main.md:12"), None)
    );
}
