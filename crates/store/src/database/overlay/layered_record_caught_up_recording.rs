use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::identity::IdentityRecord;

impl LayeredStore {
    pub fn record_caught_up_recording(
        &self,
        metadata: &[(&str, &str)],
        identity: &IdentityRecord,
        updated_at: i64,
    ) -> Result<(), StoreError> {
        self.overlay.record_caught_up_recording(metadata, identity, updated_at)
    }
}
