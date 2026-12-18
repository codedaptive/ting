//! `stat_paths`: the overlay's records that change only a file's stat.

use std::collections::BTreeSet;

use ::shared::FileRecord;

use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;

/// The paths of `overlay`'s `files` rows that are stat records over `base`: the row's `content_hash` equals the
/// base's record at the path (`base.file_by_path`), the overlay holds no nodes there, and the path is not
/// tombstoned. Such a row replaces the base's file record but leaves the base's nodes, edges and references at the
/// path visible: a single index's same-content file write keeps its rows there, and a merged answer equals one index
/// synced with the same changes (server spec rule 11). A tombstoned path's content was deleted first (a file delete,
/// or `replace_file_rows` with no content row for it), so a same-hash row written after it in the same or a later
/// transaction does not bring the base's content back.
pub(in crate::database) fn stat_paths(overlay: &Store, base: &dyn OverlayBase) -> Result<BTreeSet<String>, StoreError> {
    let mut stat = BTreeSet::new();
    for file in overlay.all_files()? {
        if is_stat(overlay, base, &file)? {
            stat.insert(file.path);
        }
    }
    Ok(stat)
}

pub(super) fn is_stat(overlay: &Store, base: &dyn OverlayBase, file: &FileRecord) -> Result<bool, StoreError> {
    let same = base.file_by_path(&file.path)?.is_some_and(|held| held.content_hash == file.content_hash);
    if !same || !overlay.nodes_by_file(&file.path)?.is_empty() {
        return Ok(false);
    }
    let tombstone = text_eq("path_tombstones", "path", &file.path);
    let tombstones = overlay.rows().count("path_tombstones", Some(&tombstone)).map_err(StoreError::Kit)?;
    Ok(tombstones == 0)
}
