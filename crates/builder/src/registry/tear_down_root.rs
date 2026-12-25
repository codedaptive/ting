use std::io;
use std::path::Path;

use repo_state::Vcs;

use super::{
    judge_root, settle_project_if_unchanged, RecordSettlement, RegisteredProject, SettleOutcome, TeardownVerdict,
};

pub fn tear_down_root(
    state_dir: &Path,
    vcs: &dyn Vcs,
    rec: &RegisteredProject,
    release: &dyn Fn(&str) -> Result<(), String>,
) -> Result<bool, String> {
    release(&rec.root).map_err(|message| format!("could not release {}: {message}", rec.root))?;
    let outcome = settle_project_if_unchanged(state_dir, rec, || Ok(settle_again(vcs, rec)))
        .map_err(|error: io::Error| format!("could not tear down {}: {error}", rec.root))?;
    Ok(outcome == SettleOutcome::Removed)
}

fn settle_again(vcs: &dyn Vcs, rec: &RegisteredProject) -> RecordSettlement {
    match judge_root(vcs, rec) {
        TeardownVerdict::Live { common_dir: Some(dir) } => RecordSettlement::UpdateCommonDir(dir),
        TeardownVerdict::Live { common_dir: None } | TeardownVerdict::Indeterminate => RecordSettlement::Keep,
        TeardownVerdict::Gone => RecordSettlement::Remove,
    }
}
