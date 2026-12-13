use ccvcslib::{ChangeKind, Vcs, VcsError};
use std::path::Path;
use vcs_fake::{Repository, Step};

#[test]
fn commit_reads_the_index_and_branches_keep_separate_heads() {
    let repo = Repository::default();
    let root = Path::new("/main");
    let other = Path::new("/other");
    repo.make_repository(root).unwrap();
    repo.apply(root, Step::Write("file", "first")).unwrap();
    repo.stage_all(root).unwrap();
    repo.apply(root, Step::Write("file", "later")).unwrap();
    let first = repo.commit_index(root, "t", "t@t", "first").unwrap();
    repo.apply(root, Step::Link(other)).unwrap();
    assert_eq!(repo.file_at_revision(root, &first, "file").unwrap().as_deref(), Some("first"));
    assert!(repo.dirty_paths(other).unwrap().is_empty());
    assert_eq!(repo.dirty_paths(root).unwrap(), ["file"]);
    repo.stage_all(root).unwrap();
    let second = repo.commit_index(root, "t", "t@t", "second").unwrap();
    assert_eq!(repo.changed_between(root, &first, &second).unwrap()[0].kind, ChangeKind::Changed);
    repo.apply(other, Step::Remove("file")).unwrap();
    repo.stage_all(other).unwrap();
    let third = repo.commit_index(other, "t", "t@t", "third").unwrap();
    assert_eq!(repo.changed_between(other, &first, &third).unwrap()[0].kind, ChangeKind::Deleted);
    assert_eq!(repo.revision(root), Ok(second.clone()));
    assert_eq!(repo.revision_distance(root, &second, &third), Ok(2));
    assert_eq!(repo.common_ancestor(root, &third.0), Ok(Some(first)));
}

#[test]
fn invalid_steps_do_not_create_files() {
    let repo = Repository::default();
    let root = Path::new("/main");
    assert_eq!(repo.apply(root, Step::Write("file", "text")), Err(VcsError::NotAWorkingCopy));
    repo.make_repository(root).unwrap();
    assert!(matches!(repo.apply(root, Step::LeaveOut("file")), Err(VcsError::Failed(_))));
    assert!(repo.files(root).unwrap().untracked.is_empty());
}
