use std::path::Path;
use std::sync::Arc;

use super::hidden_stamp::HiddenStamp;
use super::hidden_totals::HiddenTotals;
use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use super::write_base_epoch::write_base_epoch;
use super::write_hidden_totals::write_hidden_totals;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::database::search_counts::clear_search_counts_pending::clear_search_counts_pending;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::{BASE_CONTENT_REVISION_KEY, LAYER_KIND_KEY, LAYER_KIND_OVERLAY};

impl LayeredStore {
    pub fn create(
        overlay_path: &Path,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let base = base.into();
        if overlay_path.exists() {
            return Err(StoreError::LayerExists {
                path: overlay_path.to_path_buf(),
            });
        }
        let chain = base.content_chain()?;
        let pin = chain[0];
        let overlay = Store::open_writer(overlay_path)?;
        clear_search_counts_pending(overlay.rows().as_ref())?;
        let now = now_millis();
        overlay.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, now)?;
        overlay.write_transaction_settled(
            None,
            |rows| {
                upsert_metadata(rows, BASE_CONTENT_REVISION_KEY, &pin.to_string(), now)?;
                write_base_epoch(rows, &*base, now)
            },
            |rows, _, content| {
                write_hidden_totals(rows, &HiddenStamp { content, chain }, &HiddenTotals::default())
            },
        )?;
        Ok(LayeredStore::new(overlay, base))
    }
}
