use persistence_kit::StoragePredicate;

use super::OwnLayerKey;
use crate::database::query::text_eq::text_eq;

pub(super) fn layer_matches(table: &str, key: &OwnLayerKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq(table, "folder", &key.folder),
        text_eq(table, "index_folder", &key.index_folder),
    ])
}
