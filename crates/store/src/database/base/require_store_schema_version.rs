use crate::database::base::store_error::StoreError;
use crate::schema::STORE_SCHEMA_VERSION;

pub(crate) fn require_store_schema_version(found: i32) -> Result<(), StoreError> {
    if found != STORE_SCHEMA_VERSION {
        return Err(StoreError::SchemaVersion {
            found,
            expected: STORE_SCHEMA_VERSION,
        });
    }
    Ok(())
}
