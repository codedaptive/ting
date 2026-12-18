use std::collections::{BTreeSet, HashSet};

use super::super::in_place_references::in_place_references;
use super::super::overlay_base::OverlayBase;
use super::super::shadowed_reads::ShadowedReads;
use super::super::stat_paths::is_stat;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;

pub(super) fn patched_shadow(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    touched: &BTreeSet<String>,
    ids: &HashSet<String>,
) -> Result<ShadowedReads, StoreError> {
    let mut candidates: HashSet<_> = ids.union(&shadow.replaced_ids).cloned().collect();
    let mut paths = shadow.paths.clone();
    let mut stat = shadow.stat_paths.clone();
    let mut nodes = Vec::new();
    for node in &shadow.nodes {
        if touched.contains(&node.file_path) {
            candidates.insert(node.id.clone());
        } else {
            nodes.push(node.clone());
        }
    }
    for path in touched {
        paths.remove(path);
        stat.remove(path);
        match overlay.file_by_path(path)? {
            Some(file) if is_stat(overlay, base, &file)? => {
                paths.insert(path.clone());
                stat.insert(path.clone());
                continue;
            }
            None => {
                let predicate = text_eq("path_tombstones", "path", path);
                if overlay.rows().count("path_tombstones", Some(&predicate)).map_err(StoreError::Kit)? == 0 {
                    continue;
                }
            }
            Some(_) => {}
        }
        paths.insert(path.clone());
        for node in base.nodes_by_file(path)? {
            candidates.insert(node.id.clone());
            nodes.push(node);
        }
    }
    let patched = ShadowedReads::new(paths, nodes, shadow.edge_overrides.clone(), shadow.reference_overrides.clone())
        .with_stat_paths(stat);
    let lookup: Vec<_> = candidates.iter().map(String::as_str).collect();
    let held = overlay.nodes_by_ids(&lookup)?;
    let held_ids: Vec<_> = held.iter().map(|node| node.id.as_str()).collect();
    let replaced = base.nodes_by_ids(&held_ids)?.into_iter().filter(|node| !patched.hides_content(&node.file_path)).collect();
    let patched = patched.with_replaced(replaced);
    let in_place = if shadow.reference_overrides.iter().any(|key| candidates.contains(&key.from_node_id)) {
        in_place_references(overlay, base, &patched)?
    } else {
        shadow.in_place.clone()
    };
    Ok(patched.with_in_place(in_place))
}
