//! Tool logs kept before a run's disposable state is removed. The sandbox wrapper writes the fork's log layout
//! (builder.log and server.log directly under the state folder) at index time, before an index failure, and logs what
//! it finds at each path when the stop runs, before any cleanup. A run keeps its logs in <run>/tool-logs/, archived
//! after a confirmed stop and before the state, home and repo go. An adversarial source, destination or existing
//! artifact fails the run and keeps every source, repo and home; nothing is followed through a link, adopted, or
//! written over an existing file.
use std::fs;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

use crate::cleanup::{fake_log, set_var, ShRun};
use crate::test_dir::TestDir;

use super::logs_env::logs_env;
use super::logs_sandbox::logs_sandbox;

const BUILDER: &str = "builder log: cold build\n";
const SERVER: &str = "server log: serving\n";
const VICTIM: &str = "victim\n";

fn logs_run(root: &Path, env: &[(String, String)]) -> ShRun {
    super::harness(root, &["tessera", "--only-queries"], env)
}

fn logs_text(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| format!("<unreadable {}: {error}>", path.display()))
}

fn logs_is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Each (path below the run, kind) pair must have been observed by the stop, before any cleanup.
fn logs_assert_at_stop(root: &Path, expected: &[(&str, &str)]) {
    let log = fake_log(root);
    for (rel, kind) in expected {
        assert!(
            log.lines().any(|l| l == format!("observed {rel} {kind}")),
            "at the stop, {rel} was not a {kind}: {log}"
        );
    }
}

fn logs_assert_kept(run: &Path) {
    for kept in ["state", "repo", "home"] {
        assert!(
            run.join(kept).exists(),
            "{} was removed although a tool log could not be archived",
            run.join(kept).display()
        );
    }
}

#[path = "logs_success.rs"]
mod success;
#[path = "logs_sources.rs"]
mod sources;
#[path = "logs_targets.rs"]
mod targets;
#[path = "logs_retention.rs"]
mod retention;
#[path = "logs_boundaries.rs"]
mod boundaries;
#[path = "logs_copy.rs"]
mod copy;
