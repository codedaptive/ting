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
fn open_group_accepts_capture_and_rejects_unknown_modifier() {
    assert_eq!(parser("(a").open_group(), Ok(()));
    assert_eq!(parser("(?q").open_group(), Err("Invalid group"));
}
