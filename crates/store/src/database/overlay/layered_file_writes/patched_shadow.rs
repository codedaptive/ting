use std::collections::{BTreeSet, HashSet};

use super::super::is_stat::is_stat;
use super::super::overlay_base::OverlayBase;
use super::super::overlay_overrides::overlay_overrides;
use super::super::patch_in_place::patch_in_place;
use super::super::patch_overrides::patch_overrides;
use super::super::replaced_of::replaced_of;
use super::super::shadowed_reads::ShadowedReads;
use super::super::tombstoned::tombstoned;
use super::super::with_in_place_references::with_in_place_references;
use super::super::written_keys::WrittenKeys;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(super) fn patched_shadow(
    overlay: &Store,
    base: &dyn OverlayBase,
    mut shadow: ShadowedReads,
    touched: &BTreeSet<String>,
    candidates: HashSet<String>,
    written: Option<WrittenKeys>,
) -> Result<ShadowedReads, StoreError> {
    let changed_nodes = refresh_nodes(overlay, base, &mut shadow, touched, candidates)?;
    let Some(keys) = written.filter(|keys| !keys.gave_up) else {
        (shadow.edge_overrides, shadow.reference_overrides) = overlay_overrides(overlay)?;
        return with_in_place_references(overlay, base, shadow);
    };
    patch_overrides(overlay, &mut shadow, &keys)?;
    patch_in_place(overlay, base, shadow, &keys, &changed_nodes)
}

fn refresh_nodes(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &mut ShadowedReads,
    touched: &BTreeSet<String>,
    mut candidates: HashSet<String>,
) -> Result<HashSet<String>, StoreError> {
    if touched.is_empty() && candidates.is_empty() {
        return Ok(candidates);
    }
    if touched.iter().any(|path| shadow.paths.contains(path)) {
        shadow.nodes.retain(|node| {
            if !touched.contains(&node.file_path) {
                return true;
            }
            shadow.node_ids.remove(&node.id);
            candidates.insert(node.id.clone());
            false
        });
    }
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
    Ok(candidates)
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
