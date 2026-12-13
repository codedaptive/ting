use ccvcslib::{Vcs, VcsError, WorktreeLink};
use vcs_fake::{Repository, Step};
use repo_state_worktrees::{locate_repository, LocatedRepository};
use shared_paths::canonical_path;
use shared::test_repo::TempDir;

#[test]
fn a_linked_checkout_identifies_its_repository_even_with_a_different_record() {
    let tmp = TempDir::new("linked-repo");
    let repo = tmp.join("repo");
    let vcs = Repository::default();
    vcs.make_repository(&repo).unwrap();
    let linked = tmp.join("linked");
    vcs.apply(&repo, Step::Link(&linked)).unwrap();
    let found = locate_repository(&vcs, &linked, Some(&tmp.path)).unwrap();
    assert!(found.from_git_file);
    assert_eq!(canonical_path(&found.common_dir), canonical_path(&repo.join(".git")));
}

#[test]
fn only_an_absent_or_plain_checkout_can_fall_back_to_a_verified_record() {
    let tmp = TempDir::new("recorded-repo");
    let repo = tmp.join("repo");
    let vcs = Repository::default();
    vcs.make_repository(&repo).unwrap();
    let common = repo.join(".git");
    let gone = tmp.join("gone");
    assert_eq!(
        locate_repository(&vcs, &gone, Some(&common)),
        Some(LocatedRepository {
            common_dir: common.clone(),
            from_git_file: false
        })
    );
    assert_eq!(locate_repository(&vcs, &gone, Some(&repo.join("src"))), None);
    vcs.apply(&gone, Step::BrokenMarker).unwrap();
    assert_eq!(locate_repository(&vcs, &gone, Some(&common)), None);
}

#[test]
fn incomplete_or_failed_lookups_do_not_borrow_a_record() {
    use repo_state_worktrees::{classify_nested_repository_vcs, NestedVerdict};

    let dir = TempDir::new("missing-store");
    let inner = dir.join("inner");
    std::fs::create_dir(&inner).unwrap();
    let record = dir.join(".git");
    for marker in [
        Err(VcsError::Unavailable),
        Ok(WorktreeLink::Linked { admin: inner.clone(), common: None }),
        Ok(WorktreeLink::Linked { admin: inner.clone(), common: Some(inner.clone()) }),
    ] {
        let repo = Repository { marker: Some(marker), ..Default::default() };
        repo.make_repository(&dir).unwrap();
        assert_eq!(locate_repository(&repo, &inner, Some(&record)), None);
    }
    let repo = Repository {
        shared_store: Some(Box::new(|_| Err(VcsError::Unavailable))),
        ..Default::default()
    };
    repo.make_repository(&inner).unwrap();
    assert_eq!(classify_nested_repository_vcs(&repo, &inner, &dir),
        NestedVerdict::Unknown { assumed_nested: None });
}
