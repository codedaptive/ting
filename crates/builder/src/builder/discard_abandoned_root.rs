use std::path::Path;
use std::sync::MutexGuard;

use super::hold_key::HoldKey;
use super::leave_building::leave_building;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::seed::discard_abandoned_index;
use ::store::location::database_path_in;

pub(super) fn discard_abandoned_root<'a>(
    shared: &'a ServiceShared,
    root: &Path,
    folder: Option<&str>,
) -> Option<MutexGuard<'a, ServiceState>> {
    let key = HoldKey::of(root, folder);
    let folder = key.folder.as_deref();
    {
        let mut state = shared.lock();
        if state.holds.contains_key(&key) || state.building.contains(&key) {
            return None;
        }
        state.building.insert(key.clone());
    }
    let had_index = database_path_in(root, index_folder(folder).as_deref()).exists();
    let discarded = discard_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if discarded && had_index {
        shared.log(&format!("Discarded the unfinished index of {} (its build was killed).", root.display()));
    }
    let mut state = shared.lock();
    if discarded {
        state.building.remove(&key);
        shared.notify();
        return Some(state);
    }
    leave_building(&mut state, &key);
    drop(state);
    shared.notify();
    None
}
