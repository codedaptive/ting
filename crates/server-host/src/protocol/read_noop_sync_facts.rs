use super::noop_sync_facts::NoopSyncFacts;
use crate::builder::{BuilderFreshSync, ProjectBuilder};
use crate::changes::count_changes_part;
use crate::engine::Engine;
use ::repo_state::{
    count_pending_changes_report, index_settled, indexed_dirty_paths, scope_digest, Vcs, SCOPE_DIGEST_KEY,
};
use ::resolve_base::module_config::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::server_core::deadline::spawn_read;
use ::server_core::projects::open_status_project;
use ::server_core::protocol::QueuePlace;
use ::shared::git::default_vcs;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::location::database_path_in;
use ::store::{StateRead, Store};
use ::watcher::project_scan_config_in;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(super) fn read_noop_sync_facts(
    engine: &Engine,
    builder: &Arc<dyn ProjectBuilder>,
    root: &Path,
    folder: Option<&str>,
    key: Option<&str>,
    bound: Duration,
) -> NoopSyncFacts {
    let job = builder.job_place_in(root, key);
    let older_format = || Store::needs_rebuild(&database_path_in(root, folder));
    if engine.state_dir.is_none() || job != Some(QueuePlace::NotQueued) || older_format() {
        return NoopSyncFacts { job, ..Default::default() };
    }
    let sync = BuilderFreshSync::new_in(builder.clone(), key.map(str::to_string));
    let root = root.to_path_buf();
    let folder = folder.map(str::to_string);
    let read = spawn_read(move || {
        let vcs = default_vcs();
        let root = ::shared::git::canonical_path(&root);
        let layer = ::builder::registry::own_layer_folder(&vcs, &root);
        if layer {
            return Some(NoopSyncFacts { job: job.clone(), layer: true, ..Default::default() });
        }
        let project = open_status_project(&root, &[], folder.as_deref(), None).ok()?;
        let store = &project.store;
        let root = project.root.as_path();
        let name = project.db_path.parent()?.file_name()?.to_string_lossy();
        let result = store.read_one_state(|_| {
            let completion = store.completion()?;
            let copied_in = store.copied_in()?;
            let recorded_commit = store.metadata(INDEXED_AT_COMMIT_KEY)?;
            let recorded_scope = store.metadata(SCOPE_DIGEST_KEY)?;
            let recorded_module_config = store.metadata(MODULE_CONFIG_METADATA_KEY)?;
            let module_config_now = recorded_module_config
                .as_deref()
                .map(|recorded| resolved_module_config_snapshot(&StoreContext::new(store, root), Some(recorded)));
            let head = vcs.revision(root).ok().map(|revision| revision.0);
            let checkpoint = match head.as_deref() {
                Some(head) => indexed_dirty_paths(store, head)?,
                None => None,
            };
            let scope_now = head.as_ref().map(|_| scope_digest(&vcs, root));
            let dirty_now = vcs.dirty_paths(root).ok();
            let scan = project_scan_config_in(root, &name);
            let changes = count_changes_part(
                Some(&sync),
                root,
                &vcs,
                root,
                recorded_commit.as_deref(),
                || Ok(index_settled(store, &vcs, root, &scan).unwrap_or(false)),
                || ::repo_state::held_in_folder(&vcs, root)(&name) != ::repo_state::HeldVerdict::Unknown,
                |watched| count_pending_changes_report(root, store, &scan, watched),
            )?;
            Ok(NoopSyncFacts {
                completion: Some(completion),
                job: job.clone(),
                layer,
                head,
                recorded_commit,
                checkpoint,
                dirty_now,
                scope_now,
                recorded_scope,
                copied_in: Some(copied_in),
                changes: (!changes.sparse_unread).then_some(changes.counts),
                recorded_module_config,
                module_config_now,
            })
        });
        match result {
            Ok(StateRead::Read { value, .. }) => Some(value),
            _ => None,
        }
    });
    read.recv_timeout(bound).ok().flatten().unwrap_or_default()
}
