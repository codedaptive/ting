// codechi:test zit
use super::{regexp_group::RegexpGroup, regexp_parser::RegexpParser};
#[test]
fn current_reads_utf16_units_and_end() {
    let mut p = RegexpParser {
        input: "😀".encode_utf16().collect(),
        position: 0,
        captures: 0,
        total_captures: 0,
        has_names: false,
        groups: vec![RegexpGroup::default()],
        names: Default::default(),
        references: vec![],
    };
    assert_eq!(p.current(), Some('�'));
    p.position = 2;
    assert_eq!(p.current(), None);
}
