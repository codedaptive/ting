use ccvcslib::{GitVcs, Stop, VcsError};
use repo_api::RepoError;
use shared::test_repo::{add_worktree, init_repo, TempDir};
use shared_git::{repo_error, GitPaths};

#[test]
fn paths() {
    let tmp = TempDir::new("paths-contract");
    let main = init_repo(&tmp.join("main"));
    add_worktree(&main, &tmp.join("linked"));
    std::fs::create_dir(tmp.join("broken")).unwrap();
    std::fs::write(tmp.join("broken/.git"), "malformed").unwrap();
    repo_contract::paths(&GitPaths(&GitVcs::default()), &tmp.path);
}

#[test]
fn error_categories() {
    assert_eq!(repo_error(VcsError::NotAWorkingCopy), RepoError::NotAWorkingCopy);
    assert_eq!(repo_error(VcsError::Unavailable), RepoError::Unavailable);
    assert_eq!(
        repo_error(VcsError::Failed("read".into())),
        RepoError::Failed("read".into())
    );
    for stop in [Stop::Cancelled, Stop::DeadlinePassed] {
        assert_eq!(
            repo_error(VcsError::Stopped {
                stop,
                locks_left: vec![]
            }),
            RepoError::Stopped
        );
    }
}
