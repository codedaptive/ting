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
fn character_escape_handles_control_and_empty() {
    assert_eq!(parser("cA").character_escape(false), Ok(1));
    assert_eq!(
        parser("").character_escape(false),
        Err("\\ at end of pattern")
    );
}
