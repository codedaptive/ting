use super::sync_run::SyncRun;
use crate::{begin_git_index_state, GitIndexSnapshot};
use ::repo_state::Vcs;
use ::store::StoreError;

pub(super) fn open_sync_git_state<'a>(
    run: &SyncRun<'a>,
    full: bool,
    resumes: bool,
) -> Result<Option<(&'a dyn Vcs, GitIndexSnapshot)>, StoreError> {
    let Some(git) = run.options.git else {
        return Ok(None);
    };
    let snapshot = begin_git_index_state(run.store, git, run.root, full, resumes, run.indexed_at)?;
    Ok(Some((git, snapshot)))
}
