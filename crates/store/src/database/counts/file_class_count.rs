use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn file_class_count(
    store: &Store,
    class: StoragePredicate,
    paths: Option<StoragePredicate>,
) -> Result<usize, StoreError> {
    let predicate = match paths {
        Some(paths) => StoragePredicate::And(vec![class, paths]),
        None => class,
    };
    store.rows().count("files", Some(&predicate)).map_err(StoreError::Kit)
}
