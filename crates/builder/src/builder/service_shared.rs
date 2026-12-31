use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex};

use super::cold_reservation_book::ColdReservationBook;
#[cfg(any(test, feature = "test-support"))]
use super::graph_before_seal_hook::GraphBeforeSealHook;
#[cfg(any(test, feature = "test-support"))]
use super::graph_search_fill_hook::GraphSearchFillHook;
#[cfg(any(test, feature = "test-support"))]
use super::own_generation_build_hook::OwnGenerationBuildHook;
use super::service_state::ServiceState;
use super::status_view::StatusView;
use super::BuilderServiceOptions;
use ::store::registry::Registry;

pub(super) struct ServiceShared {
    pub(super) cold_reservations: ColdReservationBook,
    pub(super) options: BuilderServiceOptions,
    pub(super) state: Mutex<ServiceState>,
    pub(super) status: Mutex<Arc<StatusView>>,
    pub(super) place_sends: Mutex<()>,
    pub(super) gate_named: AtomicBool,
    pub(super) changed: Condvar,
    pub(super) registry_handle: Mutex<Arc<Registry>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) graph_before_publish: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) graph_before_seal: Mutex<Option<GraphBeforeSealHook>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) graph_search_fill: Mutex<Option<GraphSearchFillHook>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) own_generation_build: Mutex<Option<OwnGenerationBuildHook>>,
}
