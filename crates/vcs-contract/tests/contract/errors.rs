use ccvcslib::{CallControl, CancelHandle, GitVcs, Stop, Vcs, VcsError};
use repo_state_worktrees::{classify_nested_repository_vcs, NestedVerdict};
use shared::test_repo::TempDir;
use std::path::Path;
use std::time::Duration;
use vcs_fake::Repository;

fn failed_read(vcs: &impl Vcs, dir: &Path, error: VcsError) {
    assert_eq!(vcs.revision(dir), Err(error));
    assert_eq!(classify_nested_repository_vcs(vcs, dir, dir), NestedVerdict::Unknown { assumed_nested: None });
}

#[test]
fn unavailable() {
    // Git discovery caches the executable per process. Isolate PATH from the other tests.
    if std::env::var_os("TING_NO_GIT_CHILD").is_some() {
        failed_read(&GitVcs::default(), Path::new("."), VcsError::Unavailable);
        return;
    }
    failed_read(&Repository::default(), Path::new("."), VcsError::Unavailable);
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "errors::unavailable"])
        .env("TING_NO_GIT_CHILD", "1")
        .env_remove("PATH")
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&child.stdout);
    assert!(child.status.success() && report.contains("1 passed"), "{report}\n{}",
        String::from_utf8_lossy(&child.stderr));
}

#[test]
fn stopped() {
    let dir = TempDir::new("vcs-stopped");
    let handle = CancelHandle::new();
    handle.cancel();
    for (control, stop) in [
        (CallControl::default().deadline(Duration::ZERO), Stop::DeadlinePassed),
        (CallControl::default().cancel(&handle), Stop::Cancelled),
    ] {
        let error = VcsError::Stopped { stop, locks_left: vec![] };
        failed_read(&GitVcs::default().under(control), &dir, error.clone());
        let fail = error.clone();
        let fake = Repository {
            revision: Some(Err(error.clone())),
            working_copy_root: Some(Box::new(move |_| Err(fail.clone()))),
            ..Default::default()
        };
        failed_read(&fake, &dir, error);
    }
}
