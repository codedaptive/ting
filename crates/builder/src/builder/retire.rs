use super::close_released_store::close_released_store;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::store_close::StoreClose;
use super::stop_watch::stop_watch;

pub(super) fn retire(shared: &ServiceShared, key: &HoldKey, old: Hold) -> bool {
    if let Some(watch) = old.watch {
        stop_watch(shared, watch);
    }
    drop(old.search);
    close_released_store(shared, &key.root, old.store) == StoreClose::Closed
}
