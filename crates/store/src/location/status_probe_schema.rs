use std::path::Path;

use crate::database::admitted_version;
use crate::database::StoreError;
use crate::database::STATUS_BUSY_TIMEOUT_SECS;
use crate::schema::STORE_KIT_ID;

pub(super) fn status_probe_schema(path: &Path) -> Result<Option<i32>, StoreError> {
    Ok(admitted_version(path, STORE_KIT_ID, STATUS_BUSY_TIMEOUT_SECS)?.map(|(_, version)| version))
}
