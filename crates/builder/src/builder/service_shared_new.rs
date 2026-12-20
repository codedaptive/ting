use std::sync::{Arc, Condvar, Mutex};

use super::BuilderServiceOptions;
use super::service_state::ServiceState;
use super::status_view::StatusView;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn new(options: BuilderServiceOptions, state: ServiceState) -> ServiceShared {
        ServiceShared {
            options,
            status: Mutex::new(Arc::new(StatusView::new(&state))),
            state: Mutex::new(state),
            place_sends: Mutex::new(()),
            changed: Condvar::new(),
        }
    }
}
