use resolve_base_python_scope::python_code_bytes;

fn code(text: &str) -> String {
    python_code_bytes(text).map(|(_, c)| c as char).collect()
}

// Fork name-matcher.ts:580: a backslash inside a string hides the next byte, so an escaped quote does not close it.
#[test]
fn zut_code_bytes_escaped_quote_stays_inside() {
    assert_eq!(code(r#"x = "a\")" + y"#), "x =  + y");
}

// The index yielded is the byte's place in the text, so callers can slice the text there.
#[test]
fn zut_code_bytes_report_text_indexes() {
    let found: Vec<(usize, u8)> = python_code_bytes("'é'(").collect();
    assert_eq!(found, vec![(4, b'(')]);
}
