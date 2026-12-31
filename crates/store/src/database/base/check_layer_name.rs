use std::path::Path;

use persistence_kit::RowStore;

use super::check_recorded_name::check_recorded_name;
use super::read_identity::read_identity;
use super::StoreError;
use crate::identity::RecordedIdentity;
use crate::location::IdentityName;

pub(super) fn check_layer_name(
    rows: &dyn RowStore,
    path: &Path,
    name: Option<&IdentityName>,
) -> Result<Option<RecordedIdentity>, StoreError> {
    let record = read_identity(rows, path)?;
    if let Some(name) = name {
        check_recorded_name(record.clone(), path, name)?;
    }
    Ok(record)
}
