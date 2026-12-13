//! Every git that `git()` runs has automatic maintenance and garbage collection off.
//!
//! The cases read the settings back, not a trace of a commit: trace2 ignores `-c` settings, and `git()` passes the
//! test process's environment on, so tracing a commit through it would need `GIT_TRACE2_EVENT` set for the whole
//! test binary while other tests run in parallel.
use crate::test_dir::TestDir;

use super::git::git;

fn automatic_git_maintenance_is_disabled() {
    crate::cases::check(1, [
        ("maintenance_auto", ("maintenance.auto", "false")),
        ("gc_auto", ("gc.auto", "0")),
    ], |(key, expected)| {
        let dir = TestDir::new("git-auto-maintenance");
        git(&dir.path, &["init", "--quiet"]);
        assert_eq!(git(&dir.path, &["config", "--default", "unset", "--get", key]), expected);
    });
}

case_table! { automatic_git_maintenance_is_disabled, }
