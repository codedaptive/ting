// codechi:test zut
use super::statement_position::statement_position;

fn position(s: &str) -> Option<bool> {
    let units: Vec<u16> = s.encode_utf16().collect();
    statement_position(&units, 0, units.len())
}

#[test]
fn a_colon_is_a_case_label() {
    assert_eq!(position(":"), Some(true));
}

#[test]
fn then_else_and_do_take_a_statement() {
    assert_eq!(position("Then"), Some(false));
    assert_eq!(position("ELSE"), Some(false));
    assert_eq!(position("do"), Some(false));
}

#[test]
fn other_tokens_are_no_position() {
    for s in [";", ":=", "begin", "of", "x", ""] {
        assert_eq!(position(s), None, "{s}");
    }
}
