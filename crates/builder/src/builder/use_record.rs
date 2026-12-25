use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

pub(super) struct UseRecord<'a> {
    pub(super) shared: &'a ServiceShared,
    pub(super) key: HoldKey,
    pub(super) holder: &'static str,
}

impl<'a> UseRecord<'a> {
    pub(super) fn begin(shared: &'a ServiceShared, key: &HoldKey, holder: &'static str) -> Option<UseRecord<'a>> {
        let mut state = shared.lock();
        UseRecord::begin_in(shared, &mut state, key, holder)
    }

    pub(super) fn begin_in(
        shared: &'a ServiceShared,
        state: &mut ServiceState,
        key: &HoldKey,
        holder: &'static str,
    ) -> Option<UseRecord<'a>> {
        if state.removing.contains(key) {
            return None;
        }
        state.store_users.entry(key.clone()).or_default().push(holder);
        Some(UseRecord { shared, key: key.clone(), holder })
    }
}
