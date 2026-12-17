// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::top_colon::top_colon;

#[test]
fn a_path_separator_is_no_colon_and_brackets_hide_theirs() {
    let code = "a::b(x: u8): T";
    let close = pair_brackets(code);
    assert_eq!(top_colon(code.as_bytes(), 0, code.len(), &close), Some(11));
    assert_eq!(top_colon(b"a::b", 0, 4, &close), None);
}
