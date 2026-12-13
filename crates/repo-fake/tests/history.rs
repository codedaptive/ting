use repo_api::*;
use repo_fake::FakeHistory;

#[test]
fn history() {
    let mut repo = FakeHistory::default();
    repo.changes.insert(ChangesSince::LastRevision, Ok(None));
    repo_contract::initial_history(&repo);
    repo.revision = Some(Ok("b".into()));
    repo.names.insert("HEAD".into(), Ok(Some("b".into())));
    repo.ancestors.insert("a".into(), Ok(Some("a".into())));
    repo.ancestors.insert("--all".into(), Ok(None));
    let error = RepoError::Failed("invalid".into());
    repo.ancestors.insert("missing".into(), Err(error.clone()));
    for name in ["missing", "--all"] {
        repo.names.insert(name.into(), Ok(None));
    }
    repo.between.insert(("--all".into(), "b".into()), Err(error.clone()));
    repo.between.insert(("a".into(), "HEAD".into()), Err(error.clone()));
    repo.contents
        .insert(("HEAD".into(), "new.ts".into()), Err(error.clone()));
    repo.contents.insert(("b".into(), "--all".into()), Ok(None));
    let paths = vec![ChangedPath {
        path: "new.ts".into(),
        kind: ChangeKind::Added,
    }];
    repo.between.insert(("a".into(), "b".into()), Ok(paths.clone()));
    repo.between.insert(("b".into(), "b".into()), Ok(vec![]));
    repo.contents.insert(("a".into(), "new.ts".into()), Ok(None));
    repo.contents
        .insert(("b".into(), "new.ts".into()), Ok(Some("new\n".into())));
    repo.files.insert(
        "b".into(),
        Ok(vec!["README.md".into(), "new.ts".into(), "src/deep/sub/leaf.ts".into()]),
    );
    repo.files.insert("HEAD".into(), Err(error.clone()));
    for basis in [ChangesSince::LastRevision, ChangesSince::Revision("a".into())] {
        repo.changes.insert(
            basis,
            Ok(Some(Changes {
                paths: paths.clone(),
                patch: Some("+++ b/new.ts".into()),
            })),
        );
    }
    repo.changes.insert(
        ChangesSince::Revision("b".into()),
        Ok(Some(Changes {
            paths: vec![],
            patch: Some(String::new()),
        })),
    );
    repo.changes.insert(ChangesSince::Revision("--all".into()), Err(error));
    repo_contract::history(&repo, "a", "b");
    let mut outside = FakeHistory {
        revision: Some(Err(RepoError::NotAWorkingCopy)),
        ..Default::default()
    };
    outside.names.insert("HEAD".into(), Err(RepoError::NotAWorkingCopy));
    repo_contract::outside_history(&outside);
}

#[test]
fn unspecified_reads_are_unavailable() {
    use repo_fake::{FakeRepo, FakeWorkingTree};
    assert_eq!(FakeHistory::default().revision(), Err(RepoError::Unavailable));
    assert_eq!(FakeWorkingTree::default().dirty_paths(), Err(RepoError::Unavailable));
    assert_eq!(
        FakeRepo::default().count("missing".as_ref()),
        Err(RepoError::Unavailable)
    );
}
