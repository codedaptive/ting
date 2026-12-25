use std::sync::Arc;

use super::service_shared::ServiceShared;
use super::store_close::StoreClose;
use ::store::Store;

pub(super) fn close_released_store(shared: &ServiceShared, root: &str, store: Option<Arc<Store>>) -> StoreClose {
    match store.map(Arc::try_unwrap) {
        Some(Ok(store)) => match store.close() {
            Ok(()) => StoreClose::Closed,
            Err(e) => {
                shared.log(&format!("closing the index of {root}: {e}"));
                StoreClose::CloseFailed(e.to_string())
            }
        },
        Some(Err(_)) => {
            shared.log(&format!("the index of {root} is still open elsewhere; it closes when that ends"));
            StoreClose::StillOpen
        }
        None => StoreClose::Closed,
    }
}
