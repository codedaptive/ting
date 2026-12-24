use std::ops::Deref;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use ::store::Store;

pub(super) struct StoreUse<'a> {
    store: Arc<Store>,
    _record: UseRecord<'a>,
}

struct UseRecord<'a> {
    shared: &'a ServiceShared,
    key: HoldKey,
    holder: &'static str,
}

impl<'a> StoreUse<'a> {
    pub(super) fn take(shared: &'a ServiceShared, key: &HoldKey, holder: &'static str) -> Option<StoreUse<'a>> {
        let mut state = shared.lock();
        let store = state.holds.get(key).filter(|hold| !hold.closed && hold.owner)?.store.clone()?;
        state.store_users.entry(key.clone()).or_default().push(holder);
        Some(StoreUse { store, _record: UseRecord { shared, key: key.clone(), holder } })
    }
}

impl Deref for StoreUse<'_> {
    type Target = Store;

    fn deref(&self) -> &Store {
        &self.store
    }
}

impl Drop for UseRecord<'_> {
    fn drop(&mut self) {
        let mut state = self.shared.lock();
        if let Some(users) = state.store_users.get_mut(&self.key) {
            if let Some(at) = users.iter().position(|user| *user == self.holder) {
                users.remove(at);
            }
            if users.is_empty() {
                state.store_users.remove(&self.key);
            }
        }
        drop(state);
        self.shared.notify();
    }
}
