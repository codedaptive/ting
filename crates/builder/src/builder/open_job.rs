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
use super::open_index_writer::open_index_writer;
use super::own_generation_job::own_generation_job;
use super::own_generation_opened::OwnGenerationOpened;
use super::lineage_refusal::lineage_refusal;
use super::service_shared::ServiceShared;
use super::take_open_writer::take_open_writer;
use crate::folder::{foreign_index_refusal, index_folder, release_writer_lock_in};
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::shared::git::default_vcs;
use ::store::location::database_path_in;
use ::watch_sync::classify_store_error;
use crate::registry::own_layer_folder;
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
    let layered = own_layer_folder(&default_vcs(), path);
    let end = || end_job_clock(&mut shared.lock(), id, false);
    let Some(generation) = begin_open(shared, &key, layered) else {
        end();
        return Ok(());
    };
    fail_if_gone(shared, &key, generation, layered, root).inspect_err(|_| {
        end();
    })?;
    let fail = |message| {
        end();
        fail_open(shared, &key, generation, layered, message)
    };
    if let Some(over) = lineage_refusal(path) {
        if end() && layered {
            return Ok(());
        }
        return fail_open(shared, &key, generation, layered, over.message());
    }
    if !layered {
        if let Some(message) = foreign_index_refusal(path, index_folder(folder).as_deref(), "the open") {
            return fail(message);
        }
    }
    if !layered && !db_path.is_file() {
        return fail(format!("{root} has no index"));
    }
    match take_open_writer(shared, id, root, &key, generation, layered) {
        Err(message) => return fail(message),
        Ok(false) => return Ok(()),
        Ok(true) => {}
    }
    let let_go = |early: EarlyWatch| {
        early.stop(shared);
        release_writer_lock_in(path, folder, WRITER_LOCK_FILE);
    };
    let early = EarlyWatch::start(shared, &key, generation);
    let opened = if layered {
        own_generation_job(shared, path, folder, false, cancel, deadline_ms)
    } else {
        open_index_writer(&db_path, shared.options.timing.store_busy_timeout)
            .map(|store| OwnGenerationOpened::Opened(store, None))
            .map_err(|e| classify_store_error(&e))
    };
    if layered && opened.is_ok() && cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        drop(opened);
        let_go(early);
        return Ok(());
    }
    let (store, owed) = match opened {
        Ok(OwnGenerationOpened::Opened(store, synced)) => {
            let owed = open_catch_up_owed(synced.as_ref(), synced.as_ref().and_then(|_| store.completion().ok()));
            (Arc::new(store), owed)
        }
        Ok(OwnGenerationOpened::Waiting) => {
            end();
            let_go(early);
            let mut state = shared.lock();
            if state.holds.get(&key).is_none_or(|hold| hold.generation == generation) {
                request_layer_build(&mut state, &key).map_err(WatchSyncError::Failed)?;
                shared.notify();
            }
            return Ok(());
        }
        Err(error) => {
            let_go(early);
            if end() && layered {
                return Ok(());
            }
            return fail(error.message().to_string());
        }
    };
    if end() && layered {
        drop(store);
        let_go(early);
        return Ok(());
    }
    if let Some(over) = lineage_refusal(path) {
        drop(store);
        let_go(early);
        return fail_open(shared, &key, generation, layered, over.message());
    }
    install(shared, &key, generation, store, owed, early);
    Ok(())
}
