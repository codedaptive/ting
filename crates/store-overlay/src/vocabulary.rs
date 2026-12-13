use crate::LayeredStore;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_kit::StoreError;
use store_graph_adapter::native::CatalogReads;
use store_graph_adapter::native::CountReads;
use store_graph_adapter::native::SegmentVocabReads;
use store_vocab::any_name_has_segment;
use store_vocab::delete_uncarried_vocab_names;
use store_vocab::insert_name_segments;
use store_vocab::is_segmentable_kind;

/// The pin check, then the union of the base's page and the overlay's, duplicate pairs dropped, in
/// `(segment, name)` order. Each side's first `limit` pairs after `after` hold the union's first `limit`, so
/// one page of each is enough. Nothing is shadowed: the vocabulary has no file key to shadow by, and a base pair
/// whose nodes the overlay hides acts as a stale row does in the fork, which the node checks that follow drop.
impl SegmentVocabReads for LayeredStore {
    fn name_segment_vocab_after(
        &self,
        after: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<(String, String)>, StoreError> {
        self.stack.require_current_pin()?;
        let base = self.stack.base.name_segment_vocab_after(after, limit)?;
        let overlay = self.stack.overlay.name_segment_vocab_after(after, limit)?;
        Ok(merge_ascending(base, overlay, limit))
    }
}

/// Two ascending lists as one ascending list of at most `limit`, a pair in both kept once. `String` and tuple order
/// is byte order, as SQLite's BINARY collation sorts each side.
fn merge_ascending(left: Vec<(String, String)>, right: Vec<(String, String)>, limit: usize) -> Vec<(String, String)> {
    let mut merged = Vec::with_capacity(limit.min(left.len() + right.len()));
    let mut left = left.into_iter().peekable();
    let mut right = right.into_iter().peekable();
    while merged.len() < limit {
        let next = match (left.peek(), right.peek()) {
            (Some(l), Some(r)) if l == r => {
                right.next();
                left.next()
            }
            (Some(l), Some(r)) if l < r => left.next(),
            (Some(_), Some(_)) | (None, Some(_)) => right.next(),
            (Some(_), None) => left.next(),
            (None, None) => None,
        };
        let Some(next) = next else { break };
        merged.push(next);
    }
    merged
}

impl LayeredStore {
    /// `Store::heal_segment_vocab_if_empty_before` over the stack, which the overlay write handle
    /// (`LayeredStore::into_store`) answers with. `Ok(true)` when the merged vocabulary (the union of the layers') has
    /// a row; an error from that first read answers `Ok(true)` too, as the plain heal treats its own. `Ok(false)` when
    /// the merged view holds no nodes, so there is nothing to fill it from. Otherwise the segments of every distinct
    /// name of a segmentable kind in the merged view are written into the overlay's vocabulary, one overlay write
    /// transaction per page of the merged catalog (`merged_segmentable_name_pages`) where a name gives a segment, and
    /// the answer is `Ok(true)`. A page where no name gives a segment opens no write transaction, so the heal moves the
    /// overlay's revision only when it writes a vocabulary row. A heal that would write on a read-only layer is
    /// `StoreError::ReadOnly`, before any write: the plain heal's reader branch would open a writer at the overlay's
    /// path, and a sync on the handle must never do that. The base is never written: its vocabulary is the base
    /// writer's to heal.
    ///
    /// `before_write` is called once, immediately before the write transaction of the first page where a name gives a
    /// segment, so before the first vocabulary row is written; never when no row is written (the merged vocabulary
    /// has a row or its read errs, the merged view has no nodes or no segmentable name that gives a segment, or the
    /// layer is read-only). Its error stops the heal with no vocabulary row written and is returned.
    pub(crate) fn heal_segment_vocab_if_empty(
        &self,
        before_write: impl FnOnce() -> Result<(), StoreError>,
    ) -> Result<bool, StoreError> {
        if SegmentVocabReads::name_segment_vocab_after(self, None, 1).map_or(true, |rows| !rows.is_empty()) {
            return Ok(true);
        }
        if CountReads::counts(self)?.nodes == 0 {
            return Ok(false);
        }
        store_handle::database(&self.stack.overlay).require_writer()?;
        let mut before_write = Some(before_write);
        self.merged_segmentable_name_pages(|names| {
            if !any_name_has_segment(names.iter().copied()) {
                return Ok(());
            }
            if let Some(f) = before_write.take() {
                f()?;
            }
            store_handle::database(&self.stack.overlay)
                .write_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))
        })?;
        Ok(true)
    }

    /// `Store::prune_name_segment_vocab` over the stack, which the overlay write handle (`LayeredStore::into_store`)
    /// answers with. A read-only layer is `StoreError::ReadOnly` before any read. The names of segmentable nodes in
    /// the merged view are read (`merged_segmentable_name_pages`), then, in one overlay write transaction, every
    /// overlay `name_segment_vocab` row whose name none of them carries is deleted. The merged view is the measure,
    /// not the overlay's own nodes: the overlay's vocabulary holds the base names a heal copied in, and those stay
    /// while a merged node carries them. The base is never written: its vocabulary is the base writer's to prune.
    pub(crate) fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        store_handle::database(&self.stack.overlay).require_writer()?;
        let mut carried: HashSet<String> = HashSet::new();
        self.merged_segmentable_name_pages(|names| {
            carried.extend(names.into_iter().map(str::to_string));
            Ok(())
        })?;
        let carried: HashSet<&str> = carried.iter().map(String::as_str).collect();
        store_handle::database(&self.stack.overlay)
            .write_transaction(|rows| delete_uncarried_vocab_names(rows, &carried))
    }
}

/// Merged catalog rows per page: the plain heal's page size (`REBUILD_PAGE` in
/// `segment_vocab/heal_segment_vocab_if_empty_before.rs`), which keeps each hold on SQLite's write lock short for
/// readers when the visitor writes.
const PAGE: usize = 2000;

impl LayeredStore {
    /// Page the merged catalog (`CatalogReads::node_catalog_after`) `PAGE` rows at a time and hand `visit` the
    /// distinct names of each page's nodes of a segmentable kind (`is_segmentable_kind`). A name on several pages is
    /// handed once per page. Stops at the first error, from a read or from `visit`.
    pub(crate) fn merged_segmentable_name_pages(
        &self,
        mut visit: impl FnMut(BTreeSet<&str>) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        let mut after = 0;
        loop {
            let page = CatalogReads::node_catalog_after(self, after, PAGE)?;
            let Some(last) = page.last() else { return Ok(()) };
            after = last.row_id;
            visit(page.iter().filter(|node| is_segmentable_kind(node.kind)).map(|node| node.name.as_str()).collect())?;
        }
    }
}
