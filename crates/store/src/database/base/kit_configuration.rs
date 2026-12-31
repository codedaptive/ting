use std::path::Path;

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteTempStore;

use crate::database::base::store_error::StoreError;

const PAGE_CACHE_KIB: i64 = -64000;

pub(crate) fn kit_configuration(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<EstateConfiguration, StoreError> {
    crate::sqlite_memstatus_off();
    let text = path.to_str().ok_or_else(|| StoreError::InvalidPath {
        path: path.to_path_buf(),
    })?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    Ok(EstateConfiguration::new(RowKey::nil(), backend)
        .with_sqlite_cache_size(PAGE_CACHE_KIB)
        .with_sqlite_temp_store(SqliteTempStore::Memory))
}
