//! `ReferenceReads for LayeredStore`: the unresolved references over a stack.

use ::shared::{Node, ReferenceKind, UnresolvedReference};

use super::layered_page::layered_page;
use super::encode::encode;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceReads;

/// Each read runs the pin check (`shadowed_reads`) and drops the base references the overlay hides (from a hidden
/// node, or with an overridden key). Row ids are layered (`encode`): a base row's id unchanged, an overlay
/// row's `(depth << 40) | rowid`, so ids ascend base rows first and `pending_references_after` pages across both. An
/// overlay copy of an overridden base row (`ShadowedReads::in_place`: the row a park, requeue or row-id write a single
/// index makes in place acts on) answers with that base row's id, at its position, and only there. The two failed-reference
/// reads delegate to `layered_failed_references_named` and `layered_failed_references_from_nodes`.
impl ReferenceReads for LayeredStore {
    fn references_from(
        &self,
        node_id: &str,
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<_> = self
            .base
            .references_from(node_id, kinds)?
            .into_iter()
            .filter(|reference| !shadow.hides_reference(reference))
            .collect();
        references.extend(self.overlay.references_from(node_id, kinds)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
        // `Store::references_from` orders by (reference_name, id).
        references.sort_by(|a, b| (&a.reference_name, a.row_id).cmp(&(&b.reference_name, b.row_id)));
        Ok(references)
    }

    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        self.layered_pending(
            &shadow,
            |after, upper, limit| self.pending_in_place(&shadow, after, upper, limit, prerequisites, |_| true),
            after,
            limit,
            |after, limit| self.base.pending_references_after(after, limit, prerequisites),
            |after, limit| self.overlay.pending_references_after(after, limit, prerequisites),
        )
    }

    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.layered_failed_references_named(tails)
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_failed_references_from_nodes(ids, kinds)
    }
}

impl LayeredStore {
    pub(super) fn layered_pending(
        &self,
        shadow: &ShadowedReads,
        in_place_page: impl Fn(i64, Option<i64>, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
        after: i64,
        limit: usize,
        base_page: impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
        own_page: impl Fn(i64, usize) -> Result<Vec<UnresolvedReference>, StoreError>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        layered_page(
            self.depth,
            after,
            limit,
            |after, limit| {
                let (mut page, scanned) = visible_base_pending(shadow, &base_page, after, limit)?;
                page.extend(in_place_page(after, scanned, limit)?);
                page.sort_by_key(|reference| reference.row_id);
                page.truncate(limit);
                Ok(page)
            },
            |after, limit| own_pending(shadow, &own_page, after, limit),
            |_| false,
        )
    }
}

pub(super) fn visible_base_pending(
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
