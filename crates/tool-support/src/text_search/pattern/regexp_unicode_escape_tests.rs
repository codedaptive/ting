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
fn unicode_escape_decodes_braces_and_surrogate_pair() {
    assert_eq!(parser("{1f600}").unicode_escape(), Some(0x1f600));
    assert_eq!(parser(r"d83d\ude00").unicode_escape(), Some(0x1f600));
    assert_eq!(parser("{110000}").unicode_escape(), None);
}
