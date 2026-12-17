// codechi:test zut
use super::Statement;

#[test]
fn holds_the_verb_and_its_ranges() {
    let stmt = Statement { verb: "select".to_string(), span: 0..20, attrs: 7..14, body: 15..19 };
    assert_eq!(stmt.clone(), stmt);
    assert_eq!(stmt.verb, "select");
}
