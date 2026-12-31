// codechi:test zut
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind::File};
use crate::test_support::TreeVcs;
use crate::{DirState, FileSource, RevisionFileSource};

fn tree() -> TreeVcs {
    TreeVcs::new(&[(b"dir/run", File, b"test"), (b"top", File, b"x")])
}

#[test]
fn a_path_read_from_the_commit_is_a_folder_or_not() {
    let (vcs, tip) = (tree(), Revision("tip".into()));
    let source = RevisionFileSource::new(&vcs, Path::new("/repo"), Some(&tip), None);
    for (path, expected) in [
        ("/repo", DirState::Dir),
        ("/repo/dir", DirState::Dir),
        ("/repo/top", DirState::NotDir),
        ("/repo/dir/run", DirState::NotDir),
        ("/repo/missing", DirState::NotDir),
    ] {
        assert_eq!(source.dir_state(Path::new(path)), expected, "{path}");
    }
}

#[test]
fn no_revision_is_not_read() {
    let vcs = tree();
    let source = RevisionFileSource::new(&vcs, Path::new("/repo"), None, None);
    assert_eq!(source.dir_state(Path::new("/repo/dir")), DirState::NotRead);
}

#[test]
fn a_failed_commit_read_is_not_read() {
    let (mut vcs, tip) = (tree(), Revision("tip".into()));
    vcs.fail_files = true;
    let source = RevisionFileSource::new(&vcs, Path::new("/repo"), Some(&tip), None);
    assert_eq!(source.dir_state(Path::new("/repo/dir")), DirState::NotRead);
}

#[test]
fn outside_the_root_with_no_held_source_is_not_a_folder() {
    let (vcs, tip) = (tree(), Revision("tip".into()));
    let source = RevisionFileSource::new(&vcs, Path::new("/repo"), Some(&tip), None);
    assert_eq!(source.dir_state(Path::new("/other/dir")), DirState::NotDir);
}
