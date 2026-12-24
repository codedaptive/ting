use std::sync::Arc;

use super::release_outcome::ReleaseOutcome;
use super::service_shared::ServiceShared;
use ::store::Store;

pub(super) fn close_released_store(shared: &ServiceShared, root: &str, store: Option<Arc<Store>>) -> ReleaseOutcome {
    match store.map(Arc::try_unwrap) {
        Some(Ok(store)) => match store.close() {
            Ok(()) => ReleaseOutcome::Closed,
            Err(e) => {
                shared.log(&format!("closing the index of {root}: {e}"));
                ReleaseOutcome::CloseFailed(e.to_string())
            }
        },
        Some(Err(_)) => {
            shared.log(&format!("the index of {root} is still open elsewhere; it closes when that ends"));
            ReleaseOutcome::StillOpen
        }
        None => ReleaseOutcome::Closed,
    }
}
