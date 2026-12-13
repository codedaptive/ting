use resolve_base_python_text::python_indent;

// Fork name-matcher.ts:828, :28140: `l.length - l.trimStart().length` counts UTF-16 units, so the ideographic space
// U+3000 (three bytes in UTF-8) is an indent of 1.
#[test]
fn zut_indent_counts_characters_not_bytes() {
    assert_eq!(python_indent("\u{3000}x"), 1);
}
