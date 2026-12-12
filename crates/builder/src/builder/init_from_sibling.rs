use std::path::Path;
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::caught_up::caught_up;
use super::detach_progress_request::detach_progress_request;
use super::hold_key::HoldKey;
use super::hold_root::hold_root;
use super::nearest_source::nearest_source;
use super::queue_places_due::queue_places_due;
use super::queue_seed::queue_seed;
use super::seeded_build_answer::seeded_build_answer;
use super::send_queue_places::send_queue_places;
use super::service_shared::ServiceShared;
use super::sibling_init::SiblingInit;
use super::InitAnswer;
use crate::folder::index_folder;
use crate::registry::copy_in_applies;
use ::store::location::database_path_in;
use ::store::Store;

pub(super) fn init_from_sibling(shared: &ServiceShared, root: &Path, key: &HoldKey, request: u64) -> SiblingInit {
    let started = Instant::now();
    let folder = key.folder.as_deref();
    if !copy_in_applies(&shared.options.state_dir, root) {
        return SiblingInit::NoSource;
    }
    let Some((_, source)) = nearest_source(root, folder) else { return SiblingInit::NoSource };
    let mut state = shared.lock();
    let id = match queue_seed(shared, &mut state, key, &source) {
        Ok(id) => id,
        Err(message) => {
            drop(state);
            shared.log(&format!("could not queue the seed of {} from {}: {message}", key.root, source.display()));
            return SiblingInit::NoSource;
        }
    };
    state.progress_requests.entry(id.clone()).or_default().push(request);
    send_queue_places(shared, queue_places_due(&mut state));
    let (mut state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
    detach_progress_request(&mut state, &id, request);
    drop(state);
    if outcome.is_err() {
        return SiblingInit::SeedFailed;
    }
    hold_root(shared, root, folder);
    caught_up(shared, &key.root, folder);
    let counts = Store::open_reader(&database_path_in(root, index_folder(folder).as_deref()))
        .and_then(|store| store.counts())
        .unwrap_or_default();
    SiblingInit::Seeded(InitAnswer::Built {
        build: seeded_build_answer(&counts, started.elapsed().as_secs_f64() * 1000.0),
        schemaless_rebuilt: false,
    })
}
