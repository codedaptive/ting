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
fn class_ranges_and_unterminated_class() {
    assert_eq!(parser("[a-z]").character_class(), Ok(()));
    assert_eq!(
        parser("[z-a]").character_class(),
        Err("Range out of order in character class")
    );
    assert_eq!(
        parser("[a").character_class(),
        Err("Unterminated character class")
    );
}
