//! `LayeredStore`: an overlay index file stacked over a base.

use std::sync::{Arc, Mutex};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;

/// An overlay over a base. The overlay is its own store file, marked `LAYER_KIND_OVERLAY` and opened
/// as its writer (`LayeredStore::create`, `LayeredStore::open`) or read-only (`LayeredStore::open_reader`); it holds
/// the rows written over the base, the paths it deletes from the base (`path_tombstones`) and the base edges and
/// references it hides (`edge_overrides`, `reference_overrides`). It is pinned to the base
/// content revision it was built over (`BASE_CONTENT_REVISION_KEY`): its change stamps answer only while that pin
/// equals the base's current content revision (otherwise `StoreError::StaleLayer`, naming this layer). Made by
/// `LayeredStore::create`, `LayeredStore::open` or `LayeredStore::open_reader`; `LayeredStore::into_store` turns it
/// into the overlay write handle, a `Store` that answers for the stack.
pub struct LayeredStore {
    /// The overlay's own store file, opened as its writer or read-only.
    pub(in crate::database) overlay: Store,
    /// The layer below: a full index or another overlay.
    pub(in crate::database) base: Box<dyn OverlayBase>,
    /// This layer's depth in its stack: one more than the base's.
    pub(in crate::database) depth: u32,
    /// The last `ShadowedReads` built, with the (pin, overlay content revision) it was built at: an overlay write or a
    /// re-pin moves the key, so a stale entry is never used. `None` until the first read.
    pub(in crate::database) shadow_cache: Mutex<Option<((Option<u64>, u64), Arc<ShadowedReads>)>>,
    #[cfg(test)]
    pub(in crate::database) shadow_builds: std::sync::atomic::AtomicUsize,
}
