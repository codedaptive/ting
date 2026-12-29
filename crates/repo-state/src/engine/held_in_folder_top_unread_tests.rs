// codechi:test zut
use super::held_in_folder;

#[test]
fn failed_top_read_gives_unknown_without_reading_membership() {
    use crate::git::fake_vcs::FakeVcs;
    use crate::VcsError;
    use std::path::Path;

    let vcs = FakeVcs {
        working_copy_root: Box::new(|_| Err(VcsError::Failed("top failed".into()))),
        ..FakeVcs::default()
    };
    let held = held_in_folder(&vcs, Path::new("/failed-top"));
    for path in ["", "src/a.rs", "docs/"] {
        assert_eq!(held(path), super::HeldVerdict::Unknown, "{path:?}");
        assert!(vcs.calls.borrow().iter().all(|(method, _)| ![
            "own_repository", "is_sparse", "sparse_leaves_out", "tracked_entries"
        ].contains(method)), "{path:?}: {:?}", vcs.calls.borrow());
    }
}
