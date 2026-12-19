use std::path::Path;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::seed::discard_abandoned_index;
use ::store::location::database_path_in;

pub(super) fn discard_abandoned_root<'a>(
    shared: &'a ServiceShared,
    root: &Path,
    folder: Option<&str>,
) -> Option<StateGuard<'a>> {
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
    state.building.remove(&key);
    if discarded {
        shared.notify();
        return Some(state);
    }
    drop(state);
    shared.notify();
    None
}
