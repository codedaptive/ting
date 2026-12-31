// codechi:test zut
//! `collect_template_header`: the fork's `collectTemplateHeader` and `addTemplateParameter`
//! (cpp-type-aliases.ts:404-422) on headers written out by hand.

use std::collections::{BTreeSet, HashSet};

use super::collect_template_header::collect_template_header;

fn collected(text: &str, start_line: u32, start_column: u32) -> BTreeSet<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut names = HashSet::new();
    collect_template_header(&lines, start_line, start_column, &mut names);
    names.into_iter().collect()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn zut_js_whitespace_and_utf16_column() {
    let cases: &[(&str, &str, u32, u32, &[&str])] = &[
        ("feff after template", "template\u{FEFF}<typename T>\nstruct Box {", 2, 0, &["T"]),
        ("0085 after template", "template\u{85}<typename T>\nstruct Box {", 2, 0, &[]),
        ("0085 after name", "template <typename T\u{85}>\nstruct Box {", 2, 0, &[]),
        ("feff after name", "template <typename T\u{FEFF}>\nstruct Box {", 2, 0, &["T"]),
        ("astral prefix", "/*🦀*/ template <typename T>struct Box { T *p; };", 1, 28, &["T"]),
    ];
    let mut failed = 0;
    for &(label, text, line, column, expected) in cases {
        let result = std::panic::catch_unwind(|| assert_eq!(collected(text, line, column), set(expected), "{label}"));
        eprintln!("{label}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        failed += usize::from(result.is_err());
    }
    assert_eq!(failed, 0, "table rows failed");
}

#[test]
fn zut_header_on_the_line_above() {
    assert_eq!(collected("template <typename T>\nstruct Box {", 2, 0), set(&["T"]));
}

#[test]
fn zut_header_on_the_declarations_own_line_up_to_its_column() {
    assert_eq!(collected("template <class K, class V> struct Map {", 1, 28), set(&["K", "V"]));
}

#[test]
fn zut_every_parameter_form_names_its_parameter() {
    let text = "template <typename T = int, typename... Ts, int N, typename>\nclass C;";
    assert_eq!(collected(text, 2, 0), set(&["T", "Ts", "N"]));
}

/// The header is read from the last `template` before the declaration, as the fork's `lastIndexOf` does, which for a
/// template template parameter is the inner one: only `Policy` is read.
#[test]
fn zut_template_template_parameter_is_read_from_its_inner_template() {
    let text = "template <typename T, template <typename> class Policy>\nclass C;";
    assert_eq!(collected(text, 2, 0), set(&["Policy"]));
}

#[test]
fn zut_specifiers_and_macros_between_header_and_declaration() {
    let text = "template <typename T, typename... Args>\n[[nodiscard]] PROTOBUF_NDEBUG_INLINE static\nT* Create();";
    assert_eq!(collected(text, 3, 0), set(&["T", "Args"]));
}

#[test]
fn zut_header_eight_lines_above_is_read_and_nine_is_not() {
    let eight = "template <typename A,\n typename B,\n\n\n\n\n\n typename C>\nstruct S {";
    assert_eq!(collected(eight, 9, 0), set(&["A", "B", "C"]));
    let nine = "template <typename A>\n\n\n\n\n\n\n\n\nstruct S {";
    assert_eq!(collected(nine, 10, 0), set(&[]));
}

#[test]
fn zut_header_closed_by_other_code_names_nothing() {
    assert_eq!(collected("template <typename T>\nvoid f();\nstruct S {", 3, 0), set(&[]));
}
