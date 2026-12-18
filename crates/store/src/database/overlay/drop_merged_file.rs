use persistence_kit::RowStore;

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::tombstone_path::tombstone_path;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_rows_of_file::delete_rows_of_file;

pub(in crate::database) fn drop_merged_file(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    path: &str,
    held: bool,
) -> Result<usize, StoreError> {
    let shadowed = shadow.hides_path(path);
    let base_ids: Vec<String> = if shadow.hides_content(path) {
        Vec::new()
    } else {
        base.nodes_by_file(path)?.into_iter().map(|node| node.id).filter(|id| !shadow.hides_node_row(id)).collect()
    };
    let ids: Vec<&str> = base_ids.iter().map(String::as_str).collect();
    delete_rows_with_ids(
        rows,
        &[("edges", "source"), ("edges", "target"), ("unresolved_refs", "from_node_id")],
        &ids,
    )?;
    let deleted = delete_rows_of_file(rows, path)? + ids.len();
    if !held && (shadowed || !ids.is_empty() || base.file_by_path(path)?.is_some()) {
        tombstone_path(rows, path)?;
    }
    Ok(deleted)
}
