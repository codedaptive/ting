use vcs_contract::{contract, Scenario};
use ccvcslib::{CallControl, CancelHandle, GitVcs, Stop, VcsError};
use shared::test_support::TempDir;
use std::path::Path;
use std::time::Duration;

#[test]
fn unavailable() {
    // Git discovery caches the executable per process. Isolate PATH from the other tests.
    if std::env::var_os("TING_NO_GIT_CHILD").is_some() {
        contract(&GitVcs::default(), Path::new("."), Scenario::Failure(VcsError::Unavailable));
        return;
    }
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
        contract(&GitVcs::default().under(control), &dir, Scenario::Failure(error));
    }
}
