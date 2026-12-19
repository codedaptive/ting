use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::text_column::text_column;
use crate::row::sql_row;

pub(in crate::database) fn file_class_paths(
    store: &Store,
    class: StoragePredicate,
    paths: Option<StoragePredicate>,
) -> Result<Vec<String>, StoreError> {
    let predicate = match paths {
        Some(paths) => StoragePredicate::And(vec![class, paths]),
        None => class,
    };
    store.rows()
        .query_projected("files", &["path"], Some(&predicate), &ascending("files", &["path"]), None, None)
        .map_err(StoreError::Kit)?
        .into_iter()
        .map(|row| Ok(text_column(&sql_row(row).map_err(StoreError::Row)?, "path")?.to_owned()))
        .collect()
}
