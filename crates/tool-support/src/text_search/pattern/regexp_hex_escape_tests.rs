// codechi:test zit
use super::{regexp_group::RegexpGroup, regexp_parser::RegexpParser};
#[test]
fn hex_escape_consumes_only_valid_digits() {
    let mut p = RegexpParser {
        input: "41z".encode_utf16().collect(),
        position: 0,
        captures: 0,
        total_captures: 0,
        has_names: false,
        groups: vec![RegexpGroup::default()],
        names: Default::default(),
        references: vec![],
    };
    assert_eq!(p.hex_escape(2), Some(65));
    assert_eq!(p.hex_escape(1), None);
    assert_eq!(p.position, 2);
}
