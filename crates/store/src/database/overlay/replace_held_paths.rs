use std::collections::{BTreeMap, BTreeSet, HashSet};

use persistence_kit::TypedValue;

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::layered_store::LayeredStore;
use super::override_rows::OverrideRows;
use super::put_node_pairs::put_node_pairs;
use super::tombstone_path::tombstone_path;
use crate::layer_file::{HeldPath, OverrideCause};
use crate::StoreError;

pub(super) fn replace_held_paths(
    layer: &LayeredStore,
    paths: &[&str],
    held: &[HeldPath],
    tombstones: &[&str],
) -> Result<(), StoreError> {
    let shadow = layer.write_shadow()?;
    layer.layer_transaction(|rows| {
        delete_rows_with_ids(rows, &[("layer_held_paths", "path"), ("path_tombstones", "path")], paths)?;
        for entry in held {
            let values = BTreeMap::from([
                ("path".into(), TypedValue::Text(entry.path.clone())),
                ("blob_id".into(), entry.blob_id.clone().map_or(TypedValue::Null, TypedValue::Text)),
            ]);
            rows.upsert("layer_held_paths", values, &["path".into()]).map_err(StoreError::Kit)?;
        }
        let tombstoned: BTreeSet<&str> = tombstones.iter().copied().collect();
        let mut kept: BTreeSet<&str> = held.iter().map(|entry| entry.path.as_str()).collect();
        kept.extend(&tombstoned);
        let (mut returned, mut rewritten) = (HashSet::new(), HashSet::new());
        let mut removed = Vec::new();
        for path in kept.iter().chain(paths).copied().collect::<BTreeSet<_>>() {
            let below: HashSet<String> = layer.base.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            if !kept.contains(path) {
                returned.extend(below);
                continue;
            }
            rewritten.extend(below.iter().cloned());
            if tombstoned.contains(path) {
                tombstone_path(rows, path)?;
                removed.push(below);
            }
        }
        let ids: Vec<&str> = returned.iter().map(String::as_str).collect();
        delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &ids)?;
        let causes: Vec<_> = returned.iter().map(|id| OverrideCause::UnpairedNode(id.clone())).collect();
        OverrideRows::drop_causes(rows, &causes)?;
        let hidden = |id: &str| rewritten.contains(id) || (shadow.hides_node(id) && !returned.contains(id));
        for below in &removed {
            put_node_pairs(rows, &*layer.base, below, &HashSet::new(), &[], &hidden)?;
        }
        Ok(())
    })
}
