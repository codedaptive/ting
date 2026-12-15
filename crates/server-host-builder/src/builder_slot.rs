//! Where a `BuilderOnDemand` stands.

use ::builder_process_client::BuilderClient;
use std::sync::Arc;

/// Not started yet, started (the client, shared so a request runs without holding the slot's lock), or stopped
/// for good.
pub(super) enum BuilderSlot {
    Idle,
    Running(Arc<BuilderClient>),
    Stopped,
}

use super::BuilderOnDemand;
use std::sync::MutexGuard;

/// Both first-use paths start under the slot lock so concurrent calls share one client.
pub(super) fn client(builder: &BuilderOnDemand) -> Option<Arc<BuilderClient>> {
    let mut slot = slot(builder);
    match &*slot {
        BuilderSlot::Stopped => None,
        BuilderSlot::Running(client) => Some(client.clone()),
        BuilderSlot::Idle => {
            let client = Arc::new(BuilderClient::start(builder.options.clone()));
            *slot = BuilderSlot::Running(client.clone());
            Some(client)
        }
    }
}

/// The client of a running slot, with the slot's lock let go; None when idle or stopped. Starts nothing.
pub(super) fn running(builder: &BuilderOnDemand) -> Option<Arc<BuilderClient>> {
    match &*slot(builder) {
        BuilderSlot::Running(client) => Some(client.clone()),
        BuilderSlot::Idle | BuilderSlot::Stopped => None,
    }
}

/// The builder's slot, through a poisoned lock too: the slot is replaced whole, so it is never left half-written.
pub(super) fn slot(builder: &BuilderOnDemand) -> MutexGuard<'_, BuilderSlot> {
    builder.slot.lock().unwrap_or_else(|e| e.into_inner())
}
