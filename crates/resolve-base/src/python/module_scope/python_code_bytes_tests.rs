// codechi:test zut
use super::python_code_bytes;

fn code(text: &str) -> String {
    python_code_bytes(text).map(|(_, c)| c as char).collect()
}

// Fork name-matcher.ts:580-584: string contents and the quotes are skipped; code on either side is kept.
#[test]
fn zut_code_bytes_skip_quoted_contents() {
    assert_eq!(code("f('(', \"[\") + g"), "f(, ) + g");
}

// Fork name-matcher.ts:580: a backslash inside a string hides the next byte, so an escaped quote does not close it.
#[test]
fn zut_code_bytes_escaped_quote_stays_inside() {
    assert_eq!(code(r#"x = "a\")" + y"#), "x =  + y");
}

// Fork name-matcher.ts:580-581: the other quote kind inside a string is content; a backslash outside is code.
#[test]
fn zut_code_bytes_other_quote_is_content_and_bare_backslash_is_code() {
    assert_eq!(code(r#"'"(' + \"#), " + \\");
}

// The index yielded is the byte's place in the text, so callers can slice the text there.
#[test]
fn zut_code_bytes_report_text_indexes() {
    let found: Vec<(usize, u8)> = python_code_bytes("'é'(").collect();
    assert_eq!(found, vec![(4, b'(')]);
}
