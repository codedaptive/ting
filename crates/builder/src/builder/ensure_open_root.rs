use std::path::Path;

use super::ensure_root::ensure_root;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;

pub(super) fn ensure_open_root(shared: &ServiceShared, project_path: &str, folder: Option<&str>) -> EnsureOutcome {
    let mut outcome = ensure_root(shared, project_path, folder);
    if mark_open(shared, &outcome, folder) == Some(false) {
        outcome = ensure_root(shared, project_path, folder);
        mark_open(shared, &outcome, folder);
    }
    if let EnsureOutcome::Building { root } = &outcome {
        let key = HoldKey::of(Path::new(root), folder);
        let mut state = shared.lock();
        if let Some(hold) = state.holds.get_mut(&key).filter(|hold| !hold.closed) {
            hold.open = true;
        } else if state.building.contains(&key) {
            state.open_intents.insert(key);
        }
    }
    outcome
}

fn mark_open(shared: &ServiceShared, outcome: &EnsureOutcome, folder: Option<&str>) -> Option<bool> {
    let EnsureOutcome::Ready { root } = outcome else { return None };
    let key = HoldKey::of(Path::new(root), folder);
    let mut state = shared.lock();
    let hold = state.holds.get_mut(&key)?;
    if hold.closed {
        return Some(false);
    }
    hold.open = true;
    Some(true)
}
