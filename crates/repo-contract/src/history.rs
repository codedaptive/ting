//! The second commit adds new.ts. The checkout is clean.

use repo_api::*;

/// Check the one-commit boundary before adding a second revision.
pub fn initial_history<H: History>(history: &H) {
    assert_eq!(history.changes(&ChangesSince::LastRevision), Ok(None));
}

/// Compare the two commits, their text and their tracked patches.
pub fn history<H: History>(history: &H, first: &str, next: &str) {
    assert_eq!(history.revision(), Ok(next.into()));
    assert_eq!(history.resolve_revision("HEAD"), Ok(Some(next.into())));
    assert_eq!(history.resolve_revision("missing"), Ok(None));
    assert_eq!(history.resolve_revision("--all"), Ok(None));
    assert_eq!(history.common_ancestor(first), Ok(Some(first.into())));
    assert_eq!(history.common_ancestor("--all"), Ok(None));
    assert!(matches!(history.common_ancestor("missing"), Err(RepoError::Failed(_))));
    assert!(matches!(
        history.changed_between("--all", next),
        Err(RepoError::Failed(_))
    ));
    assert!(matches!(
        history.changed_between(first, "HEAD"),
        Err(RepoError::Failed(_))
    ));
    assert!(matches!(
        history.file_at_revision("HEAD", "new.ts"),
        Err(RepoError::Failed(_))
    ));
    assert_eq!(history.file_at_revision(next, "--all"), Ok(None));
    let added = ChangedPath {
        path: "new.ts".into(),
        kind: ChangeKind::Added,
    };
    assert_eq!(history.changed_between(first, next), Ok(vec![added.clone()]));
    assert_eq!(history.changed_between(next, next), Ok(vec![]));
    assert_eq!(history.file_at_revision(first, "new.ts"), Ok(None));
    assert_eq!(history.file_at_revision(next, "new.ts"), Ok(Some("new\n".into())));
    assert_eq!(
        history.files_at_revision(next),
        Ok(vec!["README.md".into(), "new.ts".into(), "src/deep/sub/leaf.ts".into()])
    );
    for basis in [ChangesSince::LastRevision, ChangesSince::Revision(first.into())] {
        let changes = history.changes(&basis).unwrap().expect("second commit");
        assert_eq!(changes.paths, [added.clone()]);
        assert!(changes.patch.unwrap().contains("+++ b/new.ts"));
    }
    assert_eq!(
        history.changes(&ChangesSince::Revision(next.into())),
        Ok(Some(Changes {
            paths: vec![],
            patch: Some(String::new())
        }))
    );
    assert!(matches!(
        history.changes(&ChangesSince::Revision("--all".into())),
        Err(RepoError::Failed(_))
    ));
    assert!(matches!(history.files_at_revision("HEAD"), Err(RepoError::Failed(_))));
}

/// An unrelated directory must not appear to contain an empty repository.
pub fn outside_history<H: History>(history: &H) {
    assert_eq!(history.revision(), Err(RepoError::NotAWorkingCopy));
    assert_eq!(history.resolve_revision("HEAD"), Err(RepoError::NotAWorkingCopy));
}
