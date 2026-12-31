use std::path::Path;

use super::checkpoint::checkpoint;
use super::checkpointed_copy::checkpointed_copy;
use super::clear_copied_identity::clear_copied_identity;
use crate::database::base::in_transaction::in_transaction;
use crate::{Store, StoreError};

impl Store {
    pub fn snapshot_graph(&self, dest: &Path) -> Result<(), StoreError> {
        let own = self.layer.as_ref().map_or(self, |layer| &layer.overlay);
        let copy = || checkpointed_copy(own.path(), dest);
        if own.writable {
            checkpoint(own)?;
            in_transaction(own.storage().as_ref(), copy, || {})?;
        } else {
            copy()?;
        }
        clear_copied_identity(dest)
    }
}
