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
fn capture_names_accept_unicode_and_reject_digit_start() {
    assert_eq!(parser("α9>").capture_name(), Ok("α9".into()));
    assert_eq!(
        parser("9>").capture_name(),
        Err("Invalid capture group name")
    );
}
