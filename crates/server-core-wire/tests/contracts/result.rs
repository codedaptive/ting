use server_core_wire::protocol::building_note::building_note;
use server_core_wire::protocol::unbuilt_directory_note::unbuilt_directory_note;
use server_core_wire::protocol::unseeded_worktree_note::unseeded_worktree_note;
use std::path::Path;

#[test]
fn pending() {
    let note = building_note(Path::new("/repo"));
    assert!(note.contains("/repo") && note.contains("retry Ting here later"));
    assert!(note.contains("Read/Grep/Glob"));
}

#[test]
fn failed_or_refused() {
    let note = |reason| unbuilt_directory_note(Path::new("/requested"), Path::new("/outer"), reason);
    let failed = note(None);
    assert_eq!(failed, note(Some("")));
    assert!(failed.contains("failed") && failed.contains("restarts"));
    let refused = note(Some("private"));
    assert!(refused.contains("private") && !refused.contains("failed"));
    for text in [failed, refused] {
        assert!(text.contains("/requested") && text.contains("/outer"));
        assert!(text.contains("Read/Grep/Glob") && text.contains(" init"));
    }
}

#[test]
fn unseeded() {
    let note = unseeded_worktree_note(Path::new("/requested"), Path::new("/worktree"));
    assert!(note.contains("/requested") && note.contains("/worktree"));
    assert!(note.contains("tries again") && note.contains(" init"));
}
