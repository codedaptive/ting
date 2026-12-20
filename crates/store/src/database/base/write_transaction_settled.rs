use persistence_kit::RowStore;

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::in_transaction::in_transaction;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::search::bump_counter::bump_counter;
use crate::database::search::bump_revision::bump_revision;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;

impl Store {
    pub(in crate::database) fn write_transaction_settled<T>(
        &self,
        base: Option<&(dyn FileReads + Sync)>,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
        settle: impl FnOnce(&dyn RowStore, &T, u64) -> Result<(), StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let rows = self.rows();
        let mut commit_failed = false;
        let result = in_transaction(
            storage.as_ref(),
            || {
                let counting = ChangeCountingRows::new(rows.as_ref(), base);
                let value = work(&counting)?;
                bump_revision(rows.as_ref())?;
                let content = if counting.changed() {
                    bump_counter(rows.as_ref(), CONTENT_REVISION_KEY)?
                } else {
                    self.content_revision()?
                };
                settle(rows.as_ref(), &value, content)?;
                Ok(value)
            },
            || commit_failed = true,
        );
        drop(rows);
        drop(storage);
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }
}
