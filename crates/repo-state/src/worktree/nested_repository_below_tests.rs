// codechi:test zit
use super::{nested_repository_below, NestedRepository};
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

#[test]
fn returns_the_assumed_repository_when_the_index_side_fails() {
    let base = temp_dir("nested-below");
    let repo = base.join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let root = repo.clone();
    let common = repo.join(".git");
    let index = base.to_path_buf();
    let vcs = FakeVcs {
        working_copy_root: Box::new(move |_| Ok(root.clone())),
        shared_store: Box::new(move |cwd| if cwd == index { Err(VcsError::Unavailable) } else { Ok(common.clone()) }),
        ..FakeVcs::default()
    };
    assert_eq!(nested_repository_below(&vcs, &repo, &base), Some(NestedRepository { root: repo.clone(), rel_path: "repo".into() }));
    assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", repo.clone()), ("shared_store", repo), ("shared_store", base.to_path_buf())]);
}

#[test]
fn returns_nothing_when_the_start_repository_is_unknown() {
    let base = temp_dir("nested-below-unknown");
    let vcs = FakeVcs::default();
    assert_eq!(nested_repository_below(&vcs, &base, &base), None);
    assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", base.to_path_buf())]);
}
