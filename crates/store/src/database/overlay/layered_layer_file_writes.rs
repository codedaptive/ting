use std::collections::{BTreeMap, HashSet};

use persistence_kit::TypedValue;

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::layered_store::LayeredStore;
use super::override_rows::OverrideRows;
use super::retarget_own_edges::retarget_own_edges;
use super::tombstone_path::tombstone_path;
use crate::database::base::write_layers_below::write_layers_below;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::layer_file::{
    EdgeOverride, HeldPath, LayerBelow, LayerFileWrites, NodePair, OverrideCause, ReferenceOverride,
};
use crate::{EdgeKey, LayerSearchTotals, ReferenceKey, Store, StoreError};

impl LayerFileWrites for LayeredStore {
    fn replace_held_paths(
        &self,
        paths: &[&str],
        held: &[HeldPath],
        tombstones: &[&str],
    ) -> Result<(), StoreError> {
        self.layer_transaction(|rows| {
            delete_rows_with_ids(rows, &[("layer_held_paths", "path"), ("path_tombstones", "path")], paths)?;
            let held_paths: HashSet<_> = held.iter().map(|entry| entry.path.as_str()).collect();
            for &path in paths {
                if held_paths.contains(path) {
                    continue;
                }
                let base = self.base.nodes_by_file(path)?;
                let ids: Vec<_> = base.iter().map(|node| node.id.as_str()).collect();
                delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &ids)?;
            }
            for entry in held {
                let values = BTreeMap::from([
                    ("path".into(), TypedValue::Text(entry.path.clone())),
                    ("blob_id".into(), entry.blob_id.clone().map_or(TypedValue::Null, TypedValue::Text)),
                ]);
                rows.upsert("layer_held_paths", values, &["path".into()]).map_err(StoreError::Kit)?;
            }
            for path in tombstones {
                tombstone_path(rows, path)?;
            }
            Ok(())
        })
    }

    fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        LayeredStore::replace_node_pairs(self, path, pairs)
    }

    fn replace_edge_overrides(&self, overrides: &[EdgeOverride]) -> Result<(), StoreError> {
        self.layer_transaction(|rows| {
            for entry in overrides {
                OverrideRows::edge(&entry.hidden).replace(rows, &entry.causes)?;
            }
            Ok(())
        })
    }

    fn replace_reference_overrides(&self, overrides: &[ReferenceOverride]) -> Result<(), StoreError> {
        self.layer_transaction(|rows| {
            for entry in overrides {
                OverrideRows::reference(&entry.hidden).replace(rows, &entry.causes)?;
            }
            Ok(())
        })
    }

    fn drop_own_edges(&self, keys: &[EdgeKey]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| {
            Ok(u64::try_from(delete_edge_rows_by_key(rows, keys)?).unwrap_or(u64::MAX))
        })
    }

    fn retarget_own_edges(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        let shadow = self.write_shadow()?;
        retarget_own_edges(self, &shadow, moves)
    }

    fn drop_edge_overrides(&self, hidden: &[EdgeKey]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| hidden.iter().try_fold(0, |count, key| {
            Ok(count + OverrideRows::edge(key).remove(rows)?)
        }))
    }

    fn drop_reference_overrides(&self, hidden: &[ReferenceKey]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| hidden.iter().try_fold(0, |count, key| {
            Ok(count + OverrideRows::reference(key).remove(rows)?)
        }))
    }

    fn retarget_edge_overrides(&self, moves: &[(EdgeKey, EdgeKey)]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| moves.iter().try_fold(0, |count, (from, to)| {
            Ok(count + OverrideRows::edge(from).retarget(rows, OverrideRows::edge(to))?)
        }))
    }

    fn retarget_reference_overrides(&self, moves: &[(ReferenceKey, ReferenceKey)]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| moves.iter().try_fold(0, |count, (from, to)| {
            Ok(count + OverrideRows::reference(from).retarget(rows, OverrideRows::reference(to))?)
        }))
    }

    fn drop_override_causes(&self, causes: &[OverrideCause]) -> Result<u64, StoreError> {
        self.layer_transaction(|rows| OverrideRows::drop_causes(rows, causes))
    }

    fn replace_layers_below(&self, below: &[LayerBelow]) -> Result<(), StoreError> {
        self.layer_transaction(|rows| write_layers_below(rows, below))
    }

    fn write_search_totals(&self, totals: &LayerSearchTotals) -> Result<(), StoreError> {
        self.layer_transaction(|rows| Store::write_layer_search_totals_on(rows, totals))
    }
}
