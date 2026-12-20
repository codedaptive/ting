use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use ::store::Store;

pub(super) fn replace_hold_store(
    state: &mut ServiceState,
    key: &HoldKey,
    generation: u64,
    fresh: &Arc<Store>,
) -> Option<Arc<Store>> {
    if !state.is_live(key, generation) {
        return None;
    }
    let hold = state.hold_mut(key, generation)?;
    let mut records = hold.records.write().unwrap_or_else(|e| e.into_inner());
    *records = Arc::downgrade(fresh);
    hold.store.replace(fresh.clone())
}
