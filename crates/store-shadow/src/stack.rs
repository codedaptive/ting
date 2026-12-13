use crate::in_place_references;
use crate::shadowed_paths;
use crate::ShadowedReads;
use persistence_kit::TypedValue;
use shared::FileRecord;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use store_handle::Store;
use store_kit::StoreError;
use store_query::query_mapped;
use store_query::text_eq;
use store_row::edge_from_row;
use store_row::unresolved_reference_from_row;
use store_graph_adapter::native::OverlayBase;
use store_types::EdgeKey;
use store_types::ReferenceKey;

/// The paths of `overlay`'s `files` rows that are stat records over `base`: the row's `content_hash` equals the
/// base's record at the path (`base.file_by_path`), the overlay holds no nodes there, and the path is not
/// tombstoned. Such a row replaces the base's file record but leaves the base's nodes, edges and references at the
/// path visible: a single index's same-content file write keeps its rows there, and a merged answer equals one index
/// synced with the same changes (server spec rule 11). A tombstoned path's content was deleted first (a file delete,
/// or `replace_file_rows` with no content row for it), so a same-hash row written after it in the same or a later
/// transaction does not bring the base's content back.
pub fn stat_paths(overlay: &Store, base: &dyn OverlayBase) -> Result<BTreeSet<String>, StoreError> {
    let mut stat = BTreeSet::new();
    for file in overlay.all_files()? {
        if is_stat(overlay, base, &file)? {
            stat.insert(file.path);
        }
    }
    Ok(stat)
}

/// Whether `file`, one of `overlay`'s records, is a stat record over `base`.
fn is_stat(overlay: &Store, base: &dyn OverlayBase, file: &FileRecord) -> Result<bool, StoreError> {
    let same = base.file_by_path(&file.path)?.is_some_and(|held| held.content_hash == file.content_hash);
    if !same || !overlay.nodes_by_file(&file.path)?.is_empty() {
        return Ok(false);
    }
    let tombstone = text_eq("path_tombstones", "path", &file.path);
    let tombstones =
        store_handle::database(overlay).rows().count("path_tombstones", Some(&tombstone)).map_err(StoreError::Kit)?;
    Ok(tombstones == 0)
}

/// The two sources and cached visibility of one overlay.
pub struct Stack {
    /// The overlay's own store file, opened as its writer or read-only.
    pub overlay: Store,
    /// The layer below: a full index or another overlay.
    pub base: Box<dyn OverlayBase>,
    /// This layer's depth in its stack: one more than the base's.
    pub depth: u32,
    /// The last `ShadowedReads` built, with the (pin, overlay content revision) it was built at: an overlay write or a
    /// re-pin moves the key, so a stale entry is never used. `None` until the first read.
    pub(crate) shadow_cache: Mutex<Option<((Option<u64>, u64), Arc<ShadowedReads>)>>,
}

impl Stack {
    /// The `ShadowedReads` of the overlay as it is now, built afresh with no pin check and no cache: what a write on
    /// a layer whose pin is stale reads, since writes never check the pin (`LayeredStore::write_shadow`). Every base
    /// row is read through `IndexRead`, so over a base that is itself an overlay it is what that base's merged view
    /// answers: the stat paths (`stat_paths`), the nodes at each content-shadowed path, the shadowed paths less the
    /// stat paths (`nodes_by_file`), the nodes elsewhere whose id the overlay holds (`nodes_by_ids`: a single index's
    /// node write replaces such a row), and the overlay references that answer in place of base rows
    /// (`in_place_references`).
    pub fn unpinned_shadow(&self) -> Result<ShadowedReads, StoreError> {
        let paths = shadowed_paths(&self.overlay)?;
        let stat = stat_paths(&self.overlay, &*self.base)?;
        let mut nodes = Vec::new();
        for path in paths.difference(&stat) {
            nodes.extend(self.base.nodes_by_file(path)?);
        }
        let shadow =
            ShadowedReads::new(paths, nodes, self.edge_overrides()?, self.reference_overrides()?).with_stat_paths(stat);
        let ids = self.overlay_node_ids()?;
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        let replaced: Vec<_> =
            self.base.nodes_by_ids(&ids)?.into_iter().filter(|node| !shadow.hides_content(&node.file_path)).collect();
        let shadow = shadow.with_replaced(replaced);
        let in_place = in_place_references(&self.overlay, &*self.base, &shadow)?;
        Ok(shadow.with_in_place(in_place))
    }

    /// The ids of the overlay's own nodes, read with only the `id` column.
    fn overlay_node_ids(&self) -> Result<Vec<String>, StoreError> {
        let rows = store_handle::database(&self.overlay)
            .rows()
            .query_projected("nodes", &["id"], None, &[], None, None)
            .map_err(StoreError::Kit)?;
        Ok(rows
            .into_iter()
            .filter_map(|row| match row.get("id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect())
    }

    /// The keys of the overlay's `edge_overrides`. Its columns are the `edges` key columns, so a row reads as an
    /// `Edge` with no metadata or provenance.
    fn edge_overrides(&self) -> Result<HashSet<EdgeKey>, StoreError> {
        let rows = query_mapped(
            store_handle::database(&self.overlay).rows().as_ref(),
            "edge_overrides",
            None,
            &[],
            None,
            edge_from_row,
        )?;
        Ok(rows.iter().map(EdgeKey::from).collect())
    }

    /// The keys of the overlay's `reference_overrides`, read as `unresolved_refs` key columns.
    fn reference_overrides(&self) -> Result<HashSet<ReferenceKey>, StoreError> {
        let rows = query_mapped(
            store_handle::database(&self.overlay).rows().as_ref(),
            "reference_overrides",
            None,
            &[],
            None,
            unresolved_reference_from_row,
        )?;
        Ok(rows.iter().map(ReferenceKey::from).collect())
    }
}
