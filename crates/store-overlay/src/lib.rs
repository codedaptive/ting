//! Open and update an overlay and answer reads over the pinned stack.

mod counts;
mod edges;
mod failed;
mod file_reads;
mod files;
mod jobs;
mod nodes;
mod open;
mod pending;
mod reference_writes;
mod references;
mod resolution_candidates;
mod resolve_writes;
mod routing;
mod state;
mod statistics;
mod sync;
mod synthesis;
mod vocabulary;

use store_handle::Store;
use store_kit::StoreError;
use store_shadow::Stack;
use store_graph_adapter::native::OverlayBase;

/// An overlay over a base. The overlay is its own store file, marked `LAYER_KIND_OVERLAY` and opened
/// as its writer (`LayeredStore::create`, `LayeredStore::open`) or read-only (`LayeredStore::open_reader`); it holds
/// the rows written over the base, the paths it deletes from the base (`path_tombstones`) and the base edges and
/// references it hides (`edge_overrides`, `reference_overrides`). It is pinned to the base
/// content revision it was built over (`BASE_CONTENT_REVISION_KEY`): its change stamps answer only while that pin
/// equals the base's current content revision (otherwise `StoreError::StaleLayer`, naming this layer). Made by
/// `LayeredStore::create`, `LayeredStore::open` or `LayeredStore::open_reader`; `LayeredStore::into_store` turns it
/// into the overlay write handle, a `Store` that answers for the stack.
pub struct LayeredStore {
    stack: Stack,
}

impl LayeredStore {
    fn new(overlay: Store, base: Box<dyn OverlayBase>) -> Self {
        Self { stack: Stack::new(overlay, base) }
    }

    /// The base content revision stored under `BASE_CONTENT_REVISION_KEY` in the overlay, or `None` when the overlay
    /// has no pin (after `LayeredStore::clear_overlay_removing`). One primary-key read; a stored value that is not a
    /// decimal `u64` is an error (`read_counter`).
    pub fn base_pin(&self) -> Result<Option<u64>, StoreError> {
        self.stack.base_pin()
    }
}
store_graph_adapter::implement_graph!(crate::LayeredStore);
