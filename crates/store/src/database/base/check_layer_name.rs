use std::path::Path;

use persistence_kit::RowStore;

use super::check_recorded_name::check_recorded_name;
use super::read_identity::read_identity;
use super::StoreError;
use crate::location::IdentityName;

pub(super) fn check_layer_name(
    rows: &dyn RowStore,
    path: &Path,
    name: &IdentityName,
) -> Result<(), StoreError> {
    check_recorded_name(read_identity(rows, path)?, path, name)
}
