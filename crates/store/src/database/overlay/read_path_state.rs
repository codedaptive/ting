use persistence_kit::RowStore;
use super::path_state::PathState;

use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::file_record_from_row;
use crate::StoreError;

pub(super) fn read_path_state(rows: &dyn RowStore, path: &str) -> Result<PathState, StoreError> {
    let exists = |table, column| {
        rows.query_projected(table, &[column], Some(&text_eq(table, column, path)), &[], Some(1), None)
            .map(|rows| !rows.is_empty()).map_err(StoreError::Kit)
    };
    let predicate = text_eq("files", "path", path);
    Ok(PathState {
        tombstoned: exists("path_tombstones", "path")?,
        record: query_mapped(rows, "files", Some(&predicate), &[], None, file_record_from_row)?.pop(),
        has_nodes: exists("nodes", "file_path")?,
    })
}
