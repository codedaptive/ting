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
fn parse_accepts_balanced_and_rejects_unterminated_group() {
    assert_eq!(parser("(a|b)+").parse(), Ok(()));
    assert_eq!(parser("(a").parse(), Err("Unterminated group"));
}
