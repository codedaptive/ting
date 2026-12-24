use std::collections::{BTreeSet, HashMap};
use std::hash::Hash;

use persistence_kit::RowStore;

use super::layered_store::LayeredStore;
use super::overlay_node_pairs::overlay_node_pairs;
use super::overlay_overrides::overlay_overrides;
use super::override_cause_text::OverrideCauseText;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::layer_file::{
    EdgeOverride, HeldPath, LayerBelow, LayerFileReads, LayerHides, LayerIdentity, NodePair,
    OverrideCause, ReferenceOverride,
};
use crate::row::read::{integer, optional_text, text};
use crate::row::{edge_from_row, unresolved_reference_from_row, KitRow, RowError};
use crate::{EdgeKey, LayerSearchTotals, ReferenceKey, StoreError};

impl LayerFileReads for LayeredStore {
    fn layer_identity(&self) -> Result<LayerIdentity, StoreError> {
        Ok(LayerIdentity {
            recorded: self.overlay.recorded_identity()?,
            content_revision: self.overlay.content_revision()?,
        })
    }

    fn layers_below_nearest_first(&self) -> Result<Vec<LayerBelow>, StoreError> {
        let mut below = query_mapped(self.overlay.rows().as_ref(), "layers_below", None, &[], None, |row| {
            Ok(LayerBelow {
                depth: integer(row, "depth")?,
                identity: text(row, "identity")?,
                commit: text(row, "commit")?,
                scope_digest: text(row, "scope_digest")?,
            })
        })?;
        below.sort_unstable_by_key(|layer| layer.depth);
        Ok(below)
    }

    fn search_totals(&self) -> Result<Option<LayerSearchTotals>, StoreError> {
        self.overlay.layer_search_totals()
    }

    fn held_paths(&self) -> Result<Vec<HeldPath>, StoreError> {
        let mut held = query_mapped(self.overlay.rows().as_ref(), "layer_held_paths", None, &[], None, |row| {
            Ok(HeldPath { path: text(row, "path")?, blob_id: optional_text(row, "blob_id")? })
        })?;
        held.sort_unstable();
        Ok(held)
    }

    fn tombstones(&self) -> Result<Vec<String>, StoreError> {
        let mut paths = query_mapped(self.overlay.rows().as_ref(), "path_tombstones", None, &[], None,
            |row| text(row, "path"))?;
        paths.sort_unstable();
        Ok(paths)
    }

    fn pairs_of_layer_nodes(&self, layer_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        pairs(self.overlay.rows().as_ref(), "layer_node_id", layer_node_ids)
    }

    fn pairs_of_base_nodes(&self, base_node_ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
        pairs(self.overlay.rows().as_ref(), "base_node_id", base_node_ids)
    }

    fn edge_overrides(&self) -> Result<Vec<EdgeOverride>, StoreError> {
        overrides(self.overlay.rows().as_ref(), "edge_overrides", "edge_override_causes",
            |row| Ok(EdgeKey::from(&edge_from_row(row)?)),
            |hidden, causes| EdgeOverride { hidden, causes })
    }

    fn reference_overrides(&self) -> Result<Vec<ReferenceOverride>, StoreError> {
        overrides(self.overlay.rows().as_ref(), "reference_overrides", "reference_override_causes",
            |row| Ok(ReferenceKey::from(&unresolved_reference_from_row(row)?)),
            |hidden, causes| ReferenceOverride { hidden, causes })
    }

    fn hides(&self) -> Result<LayerHides, StoreError> {
        let (edges, references) = overlay_overrides(&self.overlay)?;
        Ok(LayerHides {
            held_paths: LayerFileReads::held_paths(self)?.into_iter().map(|held| held.path).collect(),
            tombstones: self.tombstones()?,
            pairs: overlay_node_pairs(&self.overlay)?,
            hidden_edges: edges.into_iter().collect(),
            hidden_references: references.into_iter().collect(),
        })
    }
}

fn pairs(rows: &dyn RowStore, column: &str, ids: &[&str]) -> Result<Vec<NodePair>, StoreError> {
    let mut pairs = Vec::new();
    for predicate in text_in_chunks("layer_node_pairs", column, ids) {
        pairs.extend(query_mapped(rows, "layer_node_pairs", Some(&predicate), &[], None, |row| {
            Ok(NodePair { layer_node_id: text(row, "layer_node_id")?, base_node_id: text(row, "base_node_id")? })
        })?);
    }
    Ok(pairs)
}

fn overrides<K: Eq + Hash, T>(
    rows: &dyn RowStore,
    table: &str,
    causes: &str,
    key: fn(&KitRow) -> Result<K, RowError>,
    entry: fn(K, BTreeSet<OverrideCause>) -> T,
) -> Result<Vec<T>, StoreError> {
    let mut grouped = HashMap::<K, BTreeSet<OverrideCause>>::new();
    for row in rows.query(causes, None, &[], None, None).map_err(StoreError::Kit)? {
        let row = KitRow::from_kit(row).map_err(StoreError::Row)?;
        let cause = text(&row, "cause").map_err(StoreError::Row)?;
        grouped.entry(key(&row).map_err(StoreError::Row)?).or_default()
            .insert(OverrideCauseText::decode(&cause).map_err(StoreError::Row)?);
    }
    Ok(query_mapped(rows, table, None, &[], None, key)?.into_iter().map(|hidden| {
        let causes = grouped.remove(&hidden).unwrap_or_default();
        entry(hidden, causes)
    }).collect())
}
