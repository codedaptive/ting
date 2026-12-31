// codechi:test rit
use super::{dart_name_start, DartCode};
use ::resolve_base::test_support::uref;
use ::shared::{Language, ReferenceKind};

fn code(text: &str, line_starts: Vec<usize>) -> DartCode {
    DartCode { text: text.into(), line_starts, parts: vec![], part_of: None }
}

fn reference(name: &str, line: u32, column: u32) -> ::resolve_base::types::UnresolvedRef {
    let mut r = uref("from", name, ReferenceKind::FunctionRef, "a.dart", Language::Dart, line);
    r.column = column;
    r
}

#[test]
fn zut_dart_name_start_column_at_name() {
    assert_eq!(dart_name_start(&reference("foo", 2, 2), &code("x\n  foo", vec![0, 2])), Some(4));
}

#[test]
fn zut_dart_name_start_column_past_name() {
    assert_eq!(dart_name_start(&reference("foo", 1, 5), &code("  foo", vec![0])), Some(2));
}

#[test]
fn zut_dart_name_start_falls_back_to_first_occurrence() {
    assert_eq!(dart_name_start(&reference("foo", 1, 0), &code("  foo", vec![0])), Some(2));
}

// Fork 4fdda779 name-matcher.ts:5565.
#[test]
fn zut_fork_bug_dart_name_start_fallback_matches_inside_longer_word() {
    assert_eq!(dart_name_start(&reference("bar", 1, 0), &code("foobar bar", vec![0])), Some(3));
}

#[test]
fn zut_dart_name_start_converts_utf16_column_to_byte_offset() {
    assert_eq!(dart_name_start(&reference("foo", 1, 7), &code("😀 foo foo", vec![0])), Some(9));
}

#[test]
fn zut_dart_name_start_missing_line_or_name_is_none() {
    assert_eq!(dart_name_start(&reference("foo", 2, 0), &code("bar", vec![0])), None);
    assert_eq!(dart_name_start(&reference("foo", 1, 0), &code("bar", vec![0])), None);
}
