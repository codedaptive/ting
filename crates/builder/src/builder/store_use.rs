use std::ops::Deref;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use crate::folder::LiveHandle;
use ::store::Store;

pub(super) const SYNC_HOLDER: &str = "a sync of the root";
pub(super) const WATCHER_HOLDER: &str = "the watcher's record read";

pub(super) struct StoreUse<'a> {
    store: Arc<Store>,
    _base_handles: Arc<[LiveHandle]>,
    generation: u64,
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
        let hold = state.holds.get(key).filter(|hold| !hold.closed && hold.owner)?;
        let (store, generation) = (hold.store.clone()?, hold.generation);
        let handles = Arc::clone(&hold.base_handles);
        state.store_users.entry(key.clone()).or_default().push(holder);
        Some(StoreUse {
            store,
            _base_handles: handles,
            generation,
            _record: UseRecord { shared, key: key.clone(), holder },
        })
    }

    pub(super) fn generation(&self) -> u64 {
        self.generation
    }

    pub(super) fn arc(&self) -> &Arc<Store> {
        &self.store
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
