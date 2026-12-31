// codechi:test zit
use super::{regexp_group::RegexpGroup, regexp_parser::RegexpParser};
#[test]
fn close_without_open_group_is_unmatched() {
    let mut p = RegexpParser {
        input: vec![41],
        position: 0,
        captures: 0,
        total_captures: 0,
        has_names: false,
        groups: vec![RegexpGroup::default()],
        names: Default::default(),
        references: vec![],
    };
    assert_eq!(p.close_group(), Err("Unmatched ')'"));
}
