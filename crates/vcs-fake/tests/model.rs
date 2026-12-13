use ccvcslib::{ChangeKind, Vcs, VcsError};
use std::path::Path;
use vcs_fake::Repository;
use vcs_steps::Step;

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
    assert_eq!(repo.revision(root), Err(VcsError::NotAWorkingCopy));
    assert_eq!(repo.apply(root, Step::Write("file", "text")), Err(VcsError::NotAWorkingCopy));
    repo.make_repository(root).unwrap();
    assert!(repo.apply(root, Step::Tag("missing")).is_err());
    assert!(matches!(repo.apply(root, Step::LeaveOut("file")), Err(VcsError::Failed(_))));
    assert!(repo.files(root).unwrap().untracked.is_empty());
}

#[test]
fn failures_are_local_to_the_operation_and_directory() {
    use ccvcslib::ChangesSince;
    let repo = Repository::default();
    let root = Path::new("/main");
    let other = Path::new("/other");
    repo.make_repository(root).unwrap();
    repo.apply(root, Step::Write("tracked", "before")).unwrap();
    repo.stage_all(root).unwrap();
    let first = repo.commit_index(root, "t", "t@t", "first").unwrap();
    repo.apply(root, Step::Link(other)).unwrap();
    repo.apply(root, Step::Write("tracked", "after")).unwrap();
    for method in ["stage_all", "changes.last_revision", "patch"] {
        repo.apply(root, Step::Fail(method, VcsError::Unavailable)).unwrap();
    }
    repo.apply(root, Step::Write("file", "new")).unwrap();
    assert_eq!(repo.stage_all(root), Err(VcsError::Unavailable));
    assert_eq!(repo.tracks_path(root, "file"), Ok(false));
    repo.stage_all(other).unwrap();
    assert_eq!(repo.changes(root, &ChangesSince::LastRevision), Err(VcsError::Unavailable));
    let delta = repo.changes(root, &ChangesSince::Revision(first)).unwrap().unwrap();
    assert_eq!(delta.paths[0].path, "tracked");
    assert_eq!(delta.patch, None);
}

#[test]
fn checkout_metadata_changes_independently_of_the_store() {
    use ccvcslib::WorktreeLink;
    let repo = Repository::default();
    let root = Path::new("/main");
    let other = Path::new("/other");
    repo.make_repository(root).unwrap();
    repo.apply(root, Step::Bare).unwrap();
    assert!(repo.sibling_working_copies(root).unwrap().is_empty());
    repo.commit_index(root, "t", "t@t", "first").unwrap();
    repo.apply(root, Step::Link(other)).unwrap();
    repo.apply(other, Step::MissingCommon).unwrap();
    assert!(matches!(repo.worktree_link(other), Ok(WorktreeLink::Linked { common: None, .. })));
    repo.apply(other, Step::RedirectCommon(root)).unwrap();
    assert!(matches!(repo.worktree_link(other), Ok(WorktreeLink::Linked { common: Some(p), .. }) if p == root));
    repo.apply(other, Step::RemoveCheckout).unwrap();
    let copies = repo.sibling_working_copies(root).unwrap();
    assert_eq!(copies[0].root, other);
    assert_eq!(copies[0].revision, None);
}

#[test]
fn raw_names_and_unicode_order_are_preserved() {
    use ccvcslib::PathContent;
    let repo = Repository::default();
    let root = Path::new("/main");
    repo.make_repository(root).unwrap();
    repo.apply(root, Step::WriteRaw(b"\xff.rs", "a")).unwrap();
    for path in ["～", "😀"] { repo.apply(root, Step::Write(path, "a")).unwrap(); }
    let entries = repo.uncommitted_paths(root).unwrap();
    assert_eq!(entries[0].path, "😀".as_bytes());
    assert_eq!(entries[1].path, "～".as_bytes());
    assert_eq!(entries[2].path, b"\xff.rs");
    assert_eq!(entries[2].content, PathContent::Id("2e65efe2a145dda7ee51d1741299f848e5bf752e".into()));
}
