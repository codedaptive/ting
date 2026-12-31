// codechi:test rit
use super::building_note::building_note;
use ::server_host::protocol::session_builder_support_tests::building_text;
use std::path::Path;

#[test]
fn building_note_is_the_exact_fork_text_for_the_outcome_root() {
    let root = Path::new("/root with spaces");
    assert_eq!(building_note(root), building_text(root));
}
