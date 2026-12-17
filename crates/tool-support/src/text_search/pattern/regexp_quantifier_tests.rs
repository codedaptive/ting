// codechi:test zit
use super::{regexp_group::RegexpGroup, regexp_parser::RegexpParser};
fn parser(s: &str) -> RegexpParser {
    RegexpParser {
        input: s.encode_utf16().collect(),
        position: 0,
        captures: 0,
        total_captures: 0,
        has_names: false,
        groups: vec![RegexpGroup::default()],
        names: Default::default(),
        references: vec![],
    }
}
#[test]
fn quantifier_recognizes_lazy_and_reversed_bounds() {
    assert_eq!(parser("+?").quantifier(), Ok(true));
    assert_eq!(parser("x").quantifier(), Ok(false));
    assert_eq!(
        parser("{3,2}").quantifier(),
        Err("numbers out of order in {} quantifier")
    );
}
