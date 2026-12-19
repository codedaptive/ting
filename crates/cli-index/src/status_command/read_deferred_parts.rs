use super::collect_deferred_parts::collect_deferred_parts;
use super::count_changes_part::count_changes_part;
use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;
use ::index::read_index_status_facts;
use ::repo_state::{count_pending_changes, detect_worktree_index_mismatch, read_layer_scope, scope_digest, Vcs, SCOPE_DIGEST_KEY};
use ::shared::git::default_vcs;
use ::server_core::deadline::spawn_read;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::CliCommandCall;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{StateRead, StoreError};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::watcher::project_scan_config_in;
use std::sync::{mpsc::Receiver, Arc};

pub(super) fn read_deferred_parts(
    call: &CliCommandCall<'_>,
    handle: Arc<dyn ProjectHandle>,
    facts: &mut StatusFacts,
) -> Result<(), String> {
    let start_path = call.request.start.clone();
    let root = call.index_root.clone();
    let worktree = spawn_read(move || detect_worktree_index_mismatch(&default_vcs(), &start_path, &root));
    let initial = facts.clone();
    let counts = start(&handle, move |project| {
        read_status_facts(project.graph().store(), initial.clone())
    });
    let files = start(&handle, |project| {
        read_index_status_facts(project.graph().store(), project.root())
    });
    let index_path = facts.index_path.clone();
    let sync = call.fresh_sync.clone();
    let index_root = call.index_root.clone();
    let changes = start(&handle, move |project| {
        let store = project.graph().store();
        let root = project.root();
        let recorded = store.metadata(INDEXED_AT_COMMIT_KEY)?;
        let scan = project_scan_config_in(root, &index_path.file_name().unwrap_or_default().to_string_lossy());
        let vcs = default_vcs();
        count_changes_part(
            sync.as_deref(),
            &index_root,
            &vcs,
            root,
            recorded.as_deref(),
            || settled(store, &vcs, root, &scan),
            |watched| count_pending_changes(root, store, &scan, watched),
        )
    });
    collect_deferred_parts(&call.deadline, facts, counts, files, changes, worktree, &call.not_read_in_time)
}

fn settled(
    store: &::store::Store,
    vcs: &dyn Vcs,
    root: &std::path::Path,
    scan: &::source_files::ScanConfig,
) -> Result<bool, StoreError> {
    if !scan.include.is_empty() || !scan.include_ignored.is_empty() {
        return Ok(false);
    }
    Ok(read_layer_scope(store, vcs, root)?.is_some()
        || (store.own_completion()? == ::store::IndexCompletion::Complete
            && store.own_metadata(SCOPE_DIGEST_KEY)?
                .filter(|d| !d.is_empty())
                .is_some_and(|d| d == scope_digest(vcs, root))))
}

fn start<T: Send + 'static>(
    handle: &Arc<dyn ProjectHandle>,
    mut read: impl FnMut(&IndexedProject) -> Result<T, StoreError> + Send + 'static,
) -> Receiver<Result<StateRead<T>, String>> {
    let handle = handle.clone();
    spawn_read(move || {
        with_indexed_project(handle.as_ref(), |project| {
            project.graph().store().read_one_state(|_| read(project))
        })
            .ok_or_else(|| format!("the project at {} is not an indexed project", handle.root().display()))?
            .map_err(|error| error.to_string())
    })
}
