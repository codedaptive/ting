// codechi:test rit
use ::server_host::protocol::session_builder_support_tests::worktree_text;
use super::unseeded_worktree_note::unseeded_worktree_note;
use ::shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn unseeded_note_preserves_the_requested_path_and_uses_the_program_name_only_in_the_hint() {
    let path = Path::new("/worktree/src");
    let root = Path::new("/worktree");
    let note = unseeded_worktree_note(path, root);
    assert_eq!(note, worktree_text(path, root));
    assert!(note.contains(&format!("'{PROGRAM_NAME} init'")));
    assert!(note.contains("next Ting call"));
}
