// codechi:test zut
//! `PROGRAM_NAME` is a bare command name: nothing a shell would split.

use super::PROGRAM_NAME;

#[test]
fn the_program_name_is_a_single_word() {
    assert!(!PROGRAM_NAME.is_empty());
    assert!(PROGRAM_NAME
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-'));
}
