use std::collections::{BTreeSet, HashSet};

use super::super::is_stat::is_stat;
use super::super::overlay_base::OverlayBase;
use super::super::overlay_edge_overrides::overlay_edge_overrides;
use super::super::overlay_node_pairs::overlay_node_pairs;
use super::super::overlay_reference_overrides::overlay_reference_overrides;
use super::shadow_delta::ShadowDelta;
use super::super::replaced_of::replaced_of;
use super::super::shadowed_reads::ShadowedReads;
use super::super::tombstoned::tombstoned;
use super::super::with_in_place_references::with_in_place_references;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(super) fn patched_shadow(
    overlay: &Store,
    base: &dyn OverlayBase,
    mut shadow: ShadowedReads,
    touched: &BTreeSet<String>,
    candidates: HashSet<String>,
    delta: ShadowDelta,
) -> Result<ShadowedReads, StoreError> {
    if delta.nodes_changed {
        refresh_nodes(overlay, base, &mut shadow, touched, candidates)?;
    }
    if delta.reload_pairs() {
        shadow = shadow.with_pairs(held_pairs(overlay)?);
    }
    if delta.reload_edges() {
        shadow.edge_overrides = overlay_edge_overrides(overlay)?;
    }
    if delta.reload_references() {
        shadow.reference_overrides = overlay_reference_overrides(overlay)?;
    }
    let rebuild = delta.rebuild_in_place();
    if let Some((removed, copies)) = delta.in_place {
        if let Some((keys, groups)) = copies {
            shadow.base_groups.extend(groups);
            for (key, pairs) in keys {
                shadow.reference_overrides.insert(key);
                shadow.extend_in_place(pairs);
            }
        }
        shadow.remove_in_place(&removed);
    }
    if rebuild {
        return with_in_place_references(overlay, base, shadow);
    }
    Ok(shadow)
}

fn held_pairs(overlay: &Store) -> Result<Vec<crate::NodePair>, StoreError> {
    let mut pairs = overlay_node_pairs(overlay)?;
    if !pairs.is_empty() {
        let ids: Vec<_> = pairs.iter().map(|pair| pair.layer_node_id.as_str()).collect();
        let held: HashSet<_> = overlay.nodes_by_ids(&ids)?.into_iter().map(|node| node.id).collect();
        pairs.retain(|pair| held.contains(&pair.layer_node_id));
    }
    Ok(pairs)
}

fn refresh_nodes(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &mut ShadowedReads,
    touched: &BTreeSet<String>,
    mut candidates: HashSet<String>,
) -> Result<(), StoreError> {
    shadow.nodes.retain(|node| {
        if !touched.contains(&node.file_path) {
            return true;
        }
        shadow.node_ids.remove(&node.id);
        candidates.insert(node.id.clone());
        false
    });
    for path in touched {
        refresh_path(overlay, base, shadow, path, &mut candidates)?;
    }
    shadow.replaced.retain(|node| {
        if !touched.contains(&node.file_path) && !candidates.contains(&node.id) {
            return true;
        }
        shadow.replaced_ids.remove(&node.id);
        candidates.insert(node.id.clone());
        false
    });
    let lookup: Vec<_> = candidates.iter().map(String::as_str).collect();
    let held = overlay.nodes_by_ids(&lookup)?;
    let held_ids: Vec<_> = held.iter().map(|node| node.id.as_str()).collect();
    for node in replaced_of(base, shadow, &held_ids)? {
        shadow.replaced_ids.insert(node.id.clone());
        shadow.replaced.push(node);
    }
    Ok(())
}

fn refresh_path(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &mut ShadowedReads,
    path: &str,
    candidates: &mut HashSet<String>,
) -> Result<(), StoreError> {
    shadow.paths.remove(path);
    shadow.stat_paths.remove(path);
    match overlay.file_by_path(path)? {
        Some(file) if is_stat(overlay, base, &file)? => {
            shadow.paths.insert(path.to_owned());
            shadow.stat_paths.insert(path.to_owned());
            return Ok(());
        }
        None if !tombstoned(overlay, path)? => return Ok(()),
        _ => {}
    }
    shadow.paths.insert(path.to_owned());
    for node in base.nodes_by_file(path)? {
        candidates.insert(node.id.clone());
        shadow.node_ids.insert(node.id.clone());
        shadow.nodes.push(node);
    }
    Ok(())
}
