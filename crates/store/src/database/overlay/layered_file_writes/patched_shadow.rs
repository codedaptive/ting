use std::collections::{BTreeSet, HashSet};

use super::super::is_stat::is_stat;
use super::super::overlay_base::OverlayBase;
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
    mut candidates: HashSet<String>,
) -> Result<ShadowedReads, StoreError> {
    remove_touched_nodes(&mut shadow, touched, &mut candidates);
    for path in touched {
        refresh_path(overlay, base, &mut shadow, path, &mut candidates)?;
    }
    shadow.replaced.retain(|node| {
        if !touched.contains(&node.file_path) {
            return true;
        }
        shadow.replaced_ids.remove(&node.id);
        candidates.insert(node.id.clone());
        false
    });
    shadow.replaced.retain(|node| {
        if !candidates.contains(&node.id) {
            return true;
        }
        shadow.replaced_ids.remove(&node.id);
        false
    });
    let lookup: Vec<_> = candidates.iter().map(String::as_str).collect();
    let held = overlay.nodes_by_ids(&lookup)?;
    let held_ids: Vec<_> = held.iter().map(|node| node.id.as_str()).collect();
    for node in replaced_of(base, &shadow, &held_ids)? {
        shadow.replaced_ids.insert(node.id.clone());
        shadow.replaced.push(node);
    }
    if shadow.reference_overrides.iter().any(|key| candidates.contains(&key.from_node_id)) {
        return with_in_place_references(overlay, base, shadow);
    }
    Ok(shadow)
}

fn remove_touched_nodes(shadow: &mut ShadowedReads, touched: &BTreeSet<String>, candidates: &mut HashSet<String>) {
    let shared_ids = shadow.nodes.len() > shadow.node_ids.len();
    let mut removed = Vec::new();
    shadow.nodes.retain(|node| {
        if !touched.contains(&node.file_path) {
            return true;
        }
        removed.push(node.id.clone());
        false
    });
    let kept = (shared_ids && !removed.is_empty())
        .then(|| shadow.nodes.iter().map(|node| node.id.as_str()).collect::<HashSet<_>>());
    for id in removed {
        if kept.as_ref().is_none_or(|ids| !ids.contains(id.as_str())) {
            shadow.node_ids.remove(&id);
        }
        candidates.insert(id);
    }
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
