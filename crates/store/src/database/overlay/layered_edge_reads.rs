use std::cmp::Ordering;
use std::collections::HashSet;

use ::shared::{Edge, EdgeKind};

use super::layered_store::LayeredStore;
use super::merged_edges::merged_edges;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeReads;
use crate::row::ABSENT_COORDINATE;

impl EdgeReads for LayeredStore {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges = merged_edges(&shadow, self.base.edges_out(id, kinds)?, self.overlay.edges_out(id, kinds)?);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.target, &b.target));
        Ok(edges)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let mut edges = self.edges_into(&[id], kinds)?;
        edges.sort_by(|a, b| by_kind_then(a, b, &a.source, &b.source));
        Ok(edges)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut edges =
            merged_edges(&shadow, self.base.edges_out_of(ids, kinds)?, self.overlay.edges_out_of(ids, kinds)?);
        edges.sort_by(|a, b| (&a.source, a.kind.as_str()).cmp(&(&b.source, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let below = shadow.ids_with_pairs_below(ids);
        let below: Vec<_> = below.iter().map(String::as_str).collect();
        let base = self.base.edges_into(&below, kinds)?;
        let mut edges = merged_edges(&shadow, base, self.overlay.edges_into(ids, kinds)?);
        let requested: HashSet<_> = ids.iter().copied().collect();
        edges.retain(|edge| requested.contains(edge.target.as_str()));
        edges.sort_by(|a, b| (&a.target, a.kind.as_str()).cmp(&(&b.target, b.kind.as_str())));
        Ok(edges)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(merged_edges(&shadow, self.base.edges_of_kind(kinds)?, self.overlay.edges_of_kind(kinds)?))
    }
}

fn by_kind_then(a: &Edge, b: &Edge, a_end: &str, b_end: &str) -> Ordering {
    let coordinate = |value: Option<u32>| value.map_or(ABSENT_COORDINATE, i64::from);
    (a.kind.as_str(), a_end, coordinate(a.line), coordinate(a.column))
        .cmp(&(b.kind.as_str(), b_end, coordinate(b.line), coordinate(b.column)))
}
