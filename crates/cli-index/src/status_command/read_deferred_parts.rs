use super::collect_deferred_parts::collect_deferred_parts;
use super::count_changes_part::count_changes_part;
use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;
use super::unread_if_busy::unread_if_busy;
use ::index::read_index_status_facts;
use ::repo_state::{
    count_pending_changes_report, detect_worktree_index_mismatch, held_in_folder, index_settled,
    HeldVerdict,
};
use ::shared::git::default_vcs;
use ::server_core::deadline::spawn_read;
use ::server_core::projects::{project_as_any, ProjectHandle, StatusLineageRead, StatusProject};
use ::server_core::protocol::CliCommandCall;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{StateRead, StoreError};
use ::watcher::project_scan_config_in;
use std::sync::{mpsc::Receiver, Arc};

pub(super) fn read_deferred_parts(
    call: &CliCommandCall<'_>,
    handle: Arc<dyn ProjectHandle>,
    facts: &mut StatusFacts,
    lineage: Option<Receiver<StatusLineageRead>>,
) -> Result<(), String> {
    let start_path = call.request.start.clone();
    let root = call.index_root.clone();
    let worktree = spawn_read(move || detect_worktree_index_mismatch(&default_vcs(), &start_path, &root));
    let initial = facts.clone();
    let counts = start(&handle, move |project| {
        read_status_facts(&project.store, initial.clone())
    });
    let files = start(&handle, |project| {
        read_index_status_facts(&project.store, &project.root)
    });
    let index_path = facts.index_path.clone();
    let sync = call.fresh_sync.clone();
    let index_root = call.index_root.clone();
    let changes = start(&handle, move |project| {
        let store = &project.store;
        let root = project.root.as_path();
        let recorded = store.metadata(INDEXED_AT_COMMIT_KEY)?;
        let index_name = index_path.file_name().unwrap_or_default().to_string_lossy();
        let scan = project_scan_config_in(root, &index_name);
        let vcs = default_vcs();
        count_changes_part(
            sync.as_deref(),
            &index_root,
            &vcs,
            root,
            recorded.as_deref(),
            || Ok(index_settled(store, &vcs, root, &scan).unwrap_or(false)),
            || held_in_folder(&vcs, root)(&index_name) != HeldVerdict::Unknown,
            |watched| count_pending_changes_report(root, store, &scan, watched),
        ).map(|report| (!report.sparse_unread).then_some(report.counts))
    });
    collect_deferred_parts(&call.deadline, facts, counts, files, changes, worktree, lineage, &call.not_read_in_time)
}

fn start<T: Send + 'static>(
    handle: &Arc<dyn ProjectHandle>,
    mut read: impl FnMut(&StatusProject) -> Result<T, StoreError> + Send + 'static,
) -> Receiver<Result<Option<StateRead<T>>, String>> {
    let handle = handle.clone();
    spawn_read(move || {
        let project = project_as_any(handle.as_ref()).downcast_ref::<StatusProject>()
            .ok_or_else(|| format!("the project at {} is not an indexed project", handle.root().display()))?;
        unread_if_busy(project.store.read_one_state(|_| read(project)), StoreError::is_busy)
    })
}
