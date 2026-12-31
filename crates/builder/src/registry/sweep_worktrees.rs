//! `sweep_worktrees`: one sweep of the registry, tearing down every gone root (fork 4fdda779 teardown.ts
//! `sweepWorktrees`).
//! Proved by the zit_ tests in crates/ccting/tests/sync/builder_teardown.rs.

use std::path::Path;

use repo_state::Vcs;

use super::{
    judge_root, list_registered_projects, settle_project_if_unchanged, tear_down_root, RecordSettlement,
    SweepReport, TeardownVerdict,
};

/// The fork's `sweepWorktrees`: each registered root in turn is judged; a gone one is torn down (`tear_down_root`,
/// with `release`), pinned or not, since a pin keeps a live project open, not a removed one; a live one whose record
/// should take a common dir gets it while the record is unchanged; any other root is left for the next sweep.
/// Never fails: each root's failure is one message in `failures`, and that root stays registered.
pub fn sweep_worktrees(state_dir: &Path, vcs: &dyn Vcs, release: &dyn Fn(&str) -> Result<(), String>) -> SweepReport {
    let mut report = SweepReport::default();
    for rec in list_registered_projects(state_dir) {
        match judge_root(vcs, &rec) {
            TeardownVerdict::Gone => match tear_down_root(state_dir, vcs, &rec, release) {
                Ok(true) => report.torn.push(rec.root),
                Ok(false) => {}
                Err(message) => report.failures.push(message),
            },
            TeardownVerdict::Live { common_dir: Some(dir) } => {
                let settled = settle_project_if_unchanged(state_dir, &rec, || Ok(RecordSettlement::UpdateCommonDir(dir)));
                if let Err(error) = settled {
                    report.failures.push(format!("teardown of {} failed: {error}", rec.root));
                }
            }
            TeardownVerdict::Live { common_dir: None } | TeardownVerdict::Indeterminate => {}
        }
    }
    report
}
