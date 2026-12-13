use ccvcslib::{Vcs, VcsError};
use std::path::Path;
use tool_support_diff::ref_exists;
use vcs_fake::Repository;
use vcs_steps::Step;

#[test]
fn ref_exists_requires_a_resolved_revision() {
    let root = Path::new("/repo");
    let vcs = Repository::default();
    vcs.make_repository(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "init").unwrap();
    vcs.apply(root, Step::Tag("main")).unwrap();
    assert!(ref_exists(&vcs, root, "main"));
    assert!(!ref_exists(&vcs, root, "missing"));
    vcs.apply(root, Step::Fail("resolve_revision", VcsError::Unavailable)).unwrap();
    assert!(!ref_exists(&vcs, root, "main"));
}
