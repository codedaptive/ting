use crate::database::base::in_transaction::in_transaction;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::new_content_epoch::new_content_epoch;
use crate::database::search::read_counter::read_counter;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::{CONTENT_EPOCH_KEY, COPIED_IN_KEY};

impl Store {
    pub fn mark_copied_in(&self, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.overlay.mark_copied_in(updated_at);
        }
        self.require_writer()?;
        let mut commit_failed = false;
        let result = in_transaction(
            self.storage().as_ref(),
            || {
                let rows = self.rows();
                let rows = rows.as_ref();
                let revision = read_counter(rows, CONTENT_REVISION_KEY)?.unwrap_or(0);
                upsert_metadata(rows, CONTENT_EPOCH_KEY, &new_content_epoch(revision), updated_at)?;
                upsert_metadata(rows, COPIED_IN_KEY, &updated_at.to_string(), updated_at)
            },
            || commit_failed = true,
        );
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }
}
