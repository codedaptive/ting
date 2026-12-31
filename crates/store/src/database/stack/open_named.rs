use std::path::Path;

use super::StackOpen;
use crate::database::{Store, StoreError};
use crate::location::IdentityName;

pub(in crate::database) fn open_named(
    path: &Path,
    name: Option<&IdentityName>,
    how: StackOpen,
    overlay: bool,
) -> Result<Store, StoreError> {
    match how {
        StackOpen::Reader => Store::open_layer_reader(path, overlay, name),
        StackOpen::Status => Store::open_status_layer(path, overlay, name),
    }
}
