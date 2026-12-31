// codechi:test zut
use super::test_support::*;

#[test]
fn zut_continuation_extends_end_line_but_keeps_the_first_end_column() {
    let result = run("-module(m).\nf(X) -> ok;\nf(X) -> longer_atom.\n");
    let function = named(&result, "f");
    assert_eq!(
        (function.start_line, function.end_line, function.end_column),
        (2, 3, 11)
    );
    assert_eq!(result.nodes.iter().filter(|n| n.name == "f").count(), 1);
}

// The walker's tree is UTF-16: the comment above the function is still its docstring, text intact, after
// non-ASCII text earlier in the file.
#[test]
fn zut_a_function_after_non_ascii_text_keeps_the_comment_above_it_as_docstring() {
    let result = run("-module(m).\n%% Größe: 3 × 4.\nf(X) -> X.\n");
    assert_eq!(named(&result, "f").docstring.as_deref(), Some("Größe: 3 × 4."));
}
