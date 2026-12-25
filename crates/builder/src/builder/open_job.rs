use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::begin_open::begin_open;
use super::early_watch::EarlyWatch;
use super::end_job_clock::end_job_clock;
use super::install::install;
use super::open_catch_up_owed::open_catch_up_owed;
use super::fail_if_gone::fail_if_gone;
use super::fail_open::fail_open;
use super::request_layer_build::request_layer_build;
use super::hold_key::HoldKey;
use super::layer_catch_up::layer_catch_up;
use super::open_index_writer::open_index_writer;
use super::own_generation_job::own_generation_job;
use super::own_generation_opened::OwnGenerationOpened;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use super::take_open_writer::take_open_writer;
use crate::folder::{index_folder, release_writer_lock_in};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::watch_sync::classify_store_error;
use crate::registry::{own_layer_folder, project_layer_of, ProjectKind};
use ::watch_sync::WatchSyncError;

pub(super) fn open_job(
    shared: &Arc<ServiceShared>,
    id: &str,
    root: &str,
    folder: Option<&str>,
    cancel: Option<&AtomicBool>,
    deadline_ms: Option<u64>,
) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let key = HoldKey::of(path, folder);
    let folder = key.folder.as_deref();
    let db_path = database_path_in(path, index_folder(folder).as_deref());
    let dir = &shared.options.state_dir;
    let own_layer = own_layer_folder(&default_vcs(), path);
    let layer = project_layer_of(dir, path).filter(|layer| !own_layer && layer.kind == ProjectKind::Overlay);
    let overlay = own_layer || layer.is_some();
    let end = || end_job_clock(&mut shared.lock(), id, false);
    let Some(generation) = begin_open(shared, &key, overlay) else {
        end();
        return Ok(());
    };
    fail_if_gone(shared, &key, generation, overlay, root).inspect_err(|_| {
        end();
    })?;
    if let Some(over) = lineage_refusal(path) {
        if end() && overlay {
            return Ok(());
        }
        return fail_open(shared, &key, generation, overlay, over.message());
    }
    let waiting = || layer.as_ref().is_some_and(|layer| {
        super::unfinished_base::unfinished_base(dir, &(layer.base.clone(), key.folder.clone())).is_some()
    });
    let defer = || {
        let mut state = shared.lock();
        if state.holds.get(&key).is_none_or(|hold| hold.generation == generation) {
            request_layer_build(&mut state, &key).map_err(WatchSyncError::Failed)?;
            shared.notify();
        }
        Ok(())
    };
    if waiting() {
        end();
        return defer();
    }
    let fail = |message| {
        end();
        if waiting() {
            defer()
        } else {
            fail_open(shared, &key, generation, overlay, message)
        }
    };
    if !overlay && !db_path.is_file() {
        return fail(format!("{root} has no index"));
    }
    match take_open_writer(shared, id, root, &key, generation, overlay) {
        Err(message) => return fail(message),
        Ok(false) => return Ok(()),
        Ok(true) => {}
    }
    let let_go = |early: EarlyWatch| {
        early.stop(shared);
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    };
    let stopped = || if waiting() { defer() } else { Ok(()) };
    let early = EarlyWatch::start(shared, &key, generation);
    let opened = match &layer {
        _ if own_layer => own_generation_job(shared, path, folder, cancel, deadline_ms),
        Some(layer) => layer_catch_up(shared, path, folder, layer, cancel, deadline_ms)
            .map(|(store, synced)| OwnGenerationOpened::Opened(store, synced)),
        None => open_index_writer(&db_path, shared.options.timing.store_busy_timeout)
            .map(|store| OwnGenerationOpened::Opened(store, None))
            .map_err(|e| classify_store_error(&e)),
    };
    let own_failed = own_layer && opened.is_err();
    if overlay && !own_failed && cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        drop(opened);
        let_go(early);
        return stopped();
    }
    let (store, owed) = match opened {
        Ok(OwnGenerationOpened::Opened(store, synced)) => {
            let owed = open_catch_up_owed(synced.as_ref(), synced.as_ref().and_then(|_| store.completion().ok()));
            (Arc::new(store), owed)
        }
        Ok(OwnGenerationOpened::Waiting) => {
            end();
            let_go(early);
            return defer();
        }
        Err(error) => {
            let_go(early);
            if end() && overlay {
                return stopped();
            }
            return fail(error.message().to_string());
        }
    };
    if end() && overlay {
        drop(store);
        let_go(early);
        return stopped();
    }
    if let Some(over) = lineage_refusal(path) {
        drop(store);
        let_go(early);
        return fail_open(shared, &key, generation, overlay, over.message());
    }
    install(shared, &key, generation, store, owed, early);
    Ok(())
}
