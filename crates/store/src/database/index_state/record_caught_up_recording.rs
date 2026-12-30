use crate::database::base::file_error::file_error;
use crate::database::base::read_identity::read_identity;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::base::write_identity_record::write_identity_record;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::identity::IdentityRecord;

impl Store {
    pub fn record_caught_up_recording(
        &self,
        metadata: &[(&str, &str)],
        identity: &IdentityRecord,
        updated_at: i64,
    ) -> Result<(), StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.record_caught_up_recording(metadata, identity, updated_at);
        }
        require_writable_file(self)?;
        let recorded = self.write_transaction(|rows| {
            write_identity_record(rows, self.path(), identity)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            read_identity(rows, self.path())
        })?;
        self.refresh_origin(recorded.as_ref());
        Ok(())
    }
}

fn require_writable_file(store: &Store) -> Result<(), StoreError> {
    store.require_writer()?;
    let file = std::fs::metadata(store.path()).map_err(|error| file_error(store.path(), error))?;
    if file.permissions().readonly() {
        return Err(StoreError::ReadOnly);
    }
    Ok(())
}
