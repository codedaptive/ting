// codechi:test rit
use ::server_host::protocol::session_builder_support_tests::unbuilt_text;
use super::unbuilt_directory_note::unbuilt_directory_note;
use std::path::Path;

#[test]
fn unbuilt_notes_preserve_exact_refusal_or_failed_build_wording() {
    let path = Path::new("/plain/src");
    let root = Path::new("/plain");
    for reason in [Some("your home directory"), None, Some("")] {
        assert_eq!(unbuilt_directory_note(path, root, reason), unbuilt_text(path, root, reason));
    }
    assert_eq!(unbuilt_directory_note(path, root, Some("")), unbuilt_directory_note(path, root, None));
}
