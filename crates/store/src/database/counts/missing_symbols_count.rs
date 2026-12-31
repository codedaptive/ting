use persistence_kit::StoragePredicate;

use super::file_class_count::file_class_count;
use super::missing_symbols_predicate::missing_symbols_predicate;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn missing_symbols_count(
    store: &Store,
    paths: Option<StoragePredicate>,
) -> Result<usize, StoreError> {
    file_class_count(store, missing_symbols_predicate(), paths)
}
