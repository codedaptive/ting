use std::path::Path;

use super::{Store, StoreError};
use crate::database::stack::{open_stack_layer, StackLayer, StackOpen};

impl Store {
    pub fn open_status_reader(path: &Path) -> Result<Store, StoreError> {
        open_stack_layer(None, &StackLayer::Plain(path.to_path_buf()), StackOpen::Status, false)
    }
}
