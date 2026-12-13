use resolve_base_python_text::python_blank_string_contents;

#[test]
fn zut_blank_string_contents_open_quote_blanks_rest() {
    assert_eq!(python_blank_string_contents("x = 'abc"), "x = '   ");
}
