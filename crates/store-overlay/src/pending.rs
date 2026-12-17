use crate::LayeredStore;
use shared_model::UnresolvedReference;
use store_kit::StoreError;
use store_merge::layered_page;
use store_shadow::ShadowedReads;

impl LayeredStore {
    /// One page of pending references across the stack, as `pending_references_after` answers it: the base's rows
    /// `shadow` does not hide and the `in_place` rows (already carrying their base row ids) in base id order, then the
    /// overlay's own rows with layered ids, at most `limit`, above the layered id `after`. `base_page` and `own_page`
    /// read one page of the base's and the overlay's pending references (their own ids, the base paged on past hidden
    /// rows), so a caller narrows both the same way (`layered_pending_references_in_files_after` by file).
    pub(crate) fn layered_pending(
        &self,
        shadow: &ShadowedReads,
        in_place: &[UnresolvedReference],
        after: i64,
        limit: usize,
        base_page: impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
        own_page: impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        layered_page(
            self.stack.depth,
            after,
            limit,
            |after, limit| {
                let (mut page, scanned) = visible_base_pending(shadow, &base_page, after, limit)?;
                let reached = |id: i64| scanned.map_or(true, |last| id <= last);
                page.extend(in_place.iter().filter(|r| r.row_id.is_some_and(|id| id > after && reached(id))).cloned());
                page.sort_by_key(|reference| reference.row_id);
                page.truncate(limit);
                Ok(page)
            },
            |after, limit| own_pending(shadow, &own_page, after, limit),
            |_| false,
        )
    }
}

/// At least `limit` pending base references above `after` that `shadow` does not hide, fewer only when the base runs
/// out, paged through hidden ones with `read`; with the last base id read, or `None` when the base ran out.
fn visible_base_pending(
    shadow: &ShadowedReads,
    read: &impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
    after: i64,
    limit: usize,
) -> Result<(Vec<UnresolvedReference>, Option<i64>), StoreError> {
    let mut visible = Vec::new();
    let mut cursor = after;
    while visible.len() < limit {
        let page = read(cursor, limit)?;
        let Some(last) = page.last().and_then(|reference| reference.row_id) else { return Ok((visible, None)) };
        cursor = last;
        let exhausted = page.len() < limit;
        visible.extend(page.into_iter().filter(|reference| !shadow.hides_reference(reference)));
        if exhausted {
            return Ok((visible, None));
        }
    }
    Ok((visible, Some(cursor)))
}

/// At most `limit` of the overlay's own pending references above its row id `after` that do not answer in place of a
/// base row, with their overlay row ids, paged through the in-place ones with `read`.
fn own_pending(
    shadow: &ShadowedReads,
    read: &impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
    after: i64,
    limit: usize,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut own = Vec::new();
    let mut cursor = after;
    while own.len() < limit {
        let page = read(cursor, limit)?;
        let Some(last) = page.last().and_then(|reference| reference.row_id) else { break };
        cursor = last;
        let exhausted = page.len() < limit;
        own.extend(page.into_iter().filter(|r| !r.row_id.is_some_and(|id| shadow.in_place.contains_key(&id))));
        if exhausted {
            break;
        }
    }
    own.truncate(limit);
    Ok(own)
}

impl LayeredStore {
    /// The rows of `ReferenceReads::pending_references_after` on the stack restricted to references in `files`: the
    /// base's rows the overlay does not hide (ids unchanged), the overlay rows that answer in place of a base row (at
    /// that row's id) and the overlay's own rows (layered ids), at most `limit` above the layered id `after`, in
    /// ascending layered id. Each layer is read through its own `pending_references_in_files_after`. No files give no
    /// rows.
    pub(crate) fn layered_pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let in_place: Vec<UnresolvedReference> = store_merge::pending_in_place(&self.stack, &shadow, prerequisites)?
            .into_iter()
            .filter(|reference| reference.file_path.as_ref().is_some_and(|path| files.contains(path)))
            .collect();
        self.layered_pending(
            &shadow,
            &in_place,
            after,
            limit,
            |after, limit| Ok(self.stack.base.pending_references_in_files_after(files, after, limit, prerequisites)?),
            |after, limit| self.stack.overlay.pending_references_in_files_after(files, after, limit, prerequisites),
        )
    }
}
