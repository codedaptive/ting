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
fn interval_bounds_and_rewind() {
    assert_eq!(parser("{2,4}").interval_quantifier(), Some((2, 4)));
    let mut p = parser("{x}");
    assert_eq!(p.interval_quantifier(), None);
    assert_eq!(p.position, 0);
}
