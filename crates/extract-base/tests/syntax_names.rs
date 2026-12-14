use extract_base::tree_sitter::{initializer_signature, strip_vb_type_args};
use extract_base::is_js_whitespace;
#[test]
fn utf16_preview_keeps_the_inclusive_hundred_unit_boundary() {
    assert_eq!(initializer_signature("load()"), "= load()");
    assert_eq!(initializer_signature(&"x".repeat(100)), format!("= {}...", "x".repeat(100)));
    assert_eq!(initializer_signature(&"😀".repeat(51)), format!("= {}...", "😀".repeat(50)));
}
#[test]
fn js_whitespace_includes_line_terminators_and_excludes_similar_code_points() {
    for c in [
        '\t', '\u{000b}', '\u{000c}', ' ', '\n', '\r', '\u{00a0}', '\u{feff}', '\u{2028}', '\u{2029}', '\u{1680}', '\u{2000}',
        '\u{200a}', '\u{202f}', '\u{205f}', '\u{3000}',
    ] {
        assert!(is_js_whitespace(c), "{c:?}");
    }

    for c in [
        '\u{0085}', '\u{180e}', '\u{200b}', '\u{2027}', '\u{202a}', '\u{2060}', 'x', '\0',
    ] {
        assert!(!is_js_whitespace(c), "{c:?}");
    }
}

#[test]
fn vb_groups_stop_at_the_first_close_and_leave_unfinished_groups_alone() {
    assert_eq!(strip_vb_type_args("Ns.Foo( OF T).Bar(of V)"), "Ns.Foo.Bar");
    assert_eq!(strip_vb_type_args("Outer(Of Inner(Of T))"), "Outer)");
    for s in ["Foo()", "Foo(Offset)", "Foo(Of"] {
        assert_eq!(strip_vb_type_args(s), s);
    }
}

#[test]
fn strip_quotes_removes_one_quote_per_end_even_when_they_differ() {
    use extract_base::tree_sitter::strip_quotes;
    for (written, expected) in [("'", ""), ("\"x'", "x"), ("''x''", "'x'"), ("a'b", "a'b"), ("x\"", "x")] {
        assert_eq!(strip_quotes(written), expected);
    }
}
