use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};

use super::cold_reservation_book::ColdReservationBook;
use super::BuilderServiceOptions;
use super::service_state::ServiceState;
use super::status_view::StatusView;
use super::service_shared::ServiceShared;
use ::store::registry::Registry;

impl ServiceShared {
    pub(super) fn new(options: BuilderServiceOptions, state: ServiceState, registry: Registry) -> ServiceShared {
        ServiceShared {
            options,
            cold_reservations: ColdReservationBook::default(),
            status: Mutex::new(Arc::new(StatusView::new(&state))),
            state: Mutex::new(state),
            place_sends: Mutex::new(()),
            gate_named: AtomicBool::new(false),
            changed: Condvar::new(),
            registry_handle: Mutex::new(Arc::new(registry)),
            #[cfg(any(test, feature = "test-support"))]
            graph_before_publish: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            graph_before_seal: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            graph_search_fill: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            own_generation_build: Mutex::new(None),
        }
    }
}
