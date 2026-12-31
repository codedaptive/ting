use super::layered_store::LayeredStore;
use super::override_rows::OverrideRows;
use super::replace_held_paths::replace_held_paths;
use super::retarget_own_edges::retarget_own_edges;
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
        replace_held_paths(self, paths, held, tombstones)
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
