use ccvcslib::{Vcs, VcsError};
use source_memory::MemorySource;
use std::path::Path;
use tool_support_folder::{is_outside_folder, is_partial_folder, unheld_path_counts, NotIndexedCounts};
use vcs_fake::Repository;
use vcs_steps::Step;

#[test]
fn sparse_git_and_jj_count_only_unheld_paths() {
    let root = Path::new("/sparse");
    let vcs = Repository::default();
    let mut sources = MemorySource::default();
    let count = |sources: &MemorySource| unheld_path_counts(&vcs, sources, root);
    assert_eq!(count(&sources), NotIndexedCounts::default());
    vcs.make_repository(root).unwrap();
    for path in ["in/a.rs", "in/b.rs", "inside/out.rs", "docs/a.md", ".hidden", "LICENSE"] {
        vcs.apply(root, Step::Write(path, "text")).unwrap();
    }
    vcs.stage_all(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "first").unwrap();
    assert_eq!(count(&sources), NotIndexedCounts::default());
    for path in ["in/b.rs", "inside/out.rs", "docs/a.md", ".hidden", "LICENSE"] {
        vcs.apply(root, Step::LeaveOut(path)).unwrap();
    }
    sources.insert(root.join("in/a.rs"), "", 1);
    assert!(is_partial_folder(&vcs, &sources, root));
    assert!(is_outside_folder(&vcs, &sources, root, "./inside/out.rs"));
    assert!(!is_outside_folder(&vcs, &sources, root, "in/a.rs"));
    assert!(!is_outside_folder(&vcs, &sources, root, "typo.rs"));
    assert_eq!(count(&sources), NotIndexedCounts { code: 2, data: 1 });
    let state = root.join(".jj/working_copy/tree_state");
    sources.insert(&state, [0x1a, 4, 0x0a, 2, b'i', b'n'], 1);
    assert_eq!(count(&sources), NotIndexedCounts { code: 1, data: 1 });
    sources.insert(&state, [0xff], 2);
    assert_eq!(count(&sources), NotIndexedCounts::default());
    vcs.apply(root, Step::Fail("tracked_entries", VcsError::Unavailable)).unwrap();
    assert_eq!(count(&MemorySource::default()), NotIndexedCounts::default());
}
