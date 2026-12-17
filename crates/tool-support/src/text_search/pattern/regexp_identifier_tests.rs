// codechi:test zut
use super::regexp_identifier::regexp_identifier;

#[test]
fn identifier_start_and_part_rules() {
    assert!(regexp_identifier('α', true));
    assert!(!regexp_identifier('9', true));
    assert!(regexp_identifier('9', false));
    assert!(regexp_identifier('\u{200c}', false));
}
