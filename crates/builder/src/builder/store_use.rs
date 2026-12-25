use std::sync::Arc;

use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
pub(super) use super::use_record::UseRecord;
use ::store::Store;

pub(super) struct StoreUse<'a> {
    pub(super) store: Arc<Store>,
    _record: UseRecord<'a>,
}

impl<'a> StoreUse<'a> {
    pub(super) fn take(shared: &'a ServiceShared, key: &HoldKey, holder: &'static str) -> Option<StoreUse<'a>> {
        let mut state = shared.lock();
        let store = state.holds.get(key).filter(|hold| !hold.closed && hold.owner)?.store.clone()?;
        let record = UseRecord::begin_in(shared, &mut state, key, holder)?;
        Some(StoreUse { store, _record: record })
    }
}
