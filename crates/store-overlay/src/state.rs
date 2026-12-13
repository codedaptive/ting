use crate::LayeredStore;
use shared::UnresolvedReference;
use store_jobs::read_settled;
use store_kit::LayerId;
use store_kit::StoreError;
use store_schema::BASE_CONTENT_REVISION_KEY;
use store_shadow::shadowed_paths;
use store_graph_adapter::native::FailedReferencesBase;
use store_graph_adapter::native::IndexLayer;
use graph_api::LayerDepth;
use store_graph_adapter::native::LayerStamps;
use store_graph_adapter::native::MetadataWrites;
use store_graph_adapter::native::OverlayBase;
use store_types::LayerState;
use store_types::StateRead;

/// The layer is the overlay's own file. Every stamp first checks the pin (`LayeredStore::require_current_pin`) and
/// answers nothing on a stale or unpinned overlay. `revision` and `content_revision` are the overlay store's own
/// counters: a write to the overlay moves them, a write to the base does not (it makes the overlay stale instead).
/// `last_indexed_at` is the greatest `indexed_at` over the files the stack answers with: the overlay's files and the
/// base's files at paths the overlay neither holds nor tombstones.
impl IndexLayer for LayeredStore {
    fn layer_id(&self) -> LayerId {
        LayerId::new(self.stack.overlay.path())
    }

    fn revision(&self) -> Result<u64, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.revision()
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.content_revision()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        self.stack.require_current_pin()?;
        let overlay_files = self.stack.overlay.all_files()?;
        let shadowed = shadowed_paths(&self.stack.overlay)?;
        let base_latest = self
            .stack
            .base
            .all_files()?
            .into_iter()
            .filter(|file| !shadowed.contains(&file.path))
            .map(|file| file.indexed_at)
            .max();
        let overlay_latest = overlay_files.iter().map(|file| file.indexed_at).max();
        Ok(base_latest.max(overlay_latest))
    }
}

/// The overlay store's own entry first, then the base's entries (the base may itself be an overlay over a deeper
/// stack). No pin check: the stamps are raw, so a base that moved shows as a moved stamp.
impl LayerStamps for LayeredStore {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError> {
        let mut stamps = self.stack.overlay.layer_stamps()?;
        stamps.extend(self.stack.base.layer_stamps()?);
        Ok(stamps)
    }
}

impl LayeredStore {
    /// Run `read` on the stack so every row it uses comes from one state of every layer (server spec rule 54), as
    /// `Store::read_one_state`: a commit to the overlay or to any layer below it while `read` runs sends it round
    /// again. The states are one per layer, the overlay first, then its base's. It writes nothing, so it works on an
    /// overlay opened read-only.
    pub fn read_one_state<T>(
        &self,
        mut read: impl FnMut(&LayeredStore) -> Result<T, StoreError>,
    ) -> Result<StateRead<T>, StoreError> {
        read_settled(|| self.layer_stamps(), || read(self))
    }
}

/// An overlay sits one deeper than its base. As a base it answers its merged view through `IndexRead`, so the
/// layer above filters that view with its own shadow, its vocabulary union through `SegmentVocabReads`, its
/// sync reads' merged view through `SyncReads`, its merged top-level signature nodes through
/// `TopLevelSignatureNodes`, and its merged failed references by tail or full name, unpaired, through
/// `FailedReferencesBase`, which the layer above pairs on its own merged view.
impl LayerDepth for LayeredStore {
    fn layer_depth(&self) -> u32 {
        self.stack.depth
    }
}

impl FailedReferencesBase for LayeredStore {
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_tail_unpaired(tails)
    }

    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_by_full_name_unpaired(names)
    }
}

impl OverlayBase for LayeredStore {}

impl LayeredStore {
    /// The overlay store's own value for `key`, `None` when the overlay has none, never the base's (unlike
    /// `SyncReads::metadata`, the merged read), once the pin is checked (`LayeredStore::require_current_pin`):
    /// a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn own_metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.metadata(key)
    }
}

/// Metadata is each layer's own: the value goes into the overlay's metadata, and the base's is not touched. The pin
/// key, `BASE_CONTENT_REVISION_KEY`, is refused with `StoreError::PinBySetMetadata`: `LayeredStore::create`,
/// `write_batch_pinned` and `write_batch_with_metadata` set it in a write transaction, which moves the overlay's
/// revision that `read_one_state` compares.
impl MetadataWrites for LayeredStore {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        if key == BASE_CONTENT_REVISION_KEY {
            return Err(StoreError::PinBySetMetadata);
        }
        self.stack.overlay.set_metadata(key, value, updated_at)
    }
}
