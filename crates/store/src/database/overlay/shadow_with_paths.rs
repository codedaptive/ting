use std::sync::Arc;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn shadow_with_paths(
    base: &dyn OverlayBase,
    shadow: &mut Arc<ShadowedReads>,
    content: &[&str],
    stat: &[&str],
) -> Result<(), StoreError> {
    if content.is_empty() && stat.is_empty() {
        return Ok(());
    }
    if let Some(owned) = Arc::get_mut(shadow) {
        return widen(base, owned, content, stat);
    }
    let mut owned = copy_shadow(shadow);
    widen(base, &mut owned, content, stat)?;
    *shadow = Arc::new(owned);
    Ok(())
}

pub(super) fn copy_shadow(shadow: &ShadowedReads) -> ShadowedReads {
    let mut copy = ShadowedReads::new(
        shadow.paths.clone(),
        shadow.nodes.clone(),
        shadow.edge_overrides.clone(),
        shadow.reference_overrides.clone(),
    )
    .with_stat_paths(shadow.stat_paths.clone())
    .with_replaced(shadow.replaced.clone())
    .with_in_place(shadow.in_place.clone());
    copy.layer_by_base = shadow.layer_by_base.clone();
    copy.base_by_layer = shadow.base_by_layer.clone();
    copy.base_groups = shadow.base_groups.clone();
    copy
}

fn widen(base: &dyn OverlayBase, shadow: &mut ShadowedReads, content: &[&str], stat: &[&str]) -> Result<(), StoreError> {
    let mut removed = false;
    for &path in content {
        if shadow.hides_content(path) {
            continue;
        }
        shadow.stat_paths.remove(path);
        shadow.paths.insert(path.to_owned());
        for node in base.nodes_by_file(path)? {
            removed |= shadow.replaced_ids.remove(&node.id);
            shadow.node_ids.insert(node.id.clone());
            shadow.nodes.push(node);
        }
    }
    if removed {
        shadow.replaced.retain(|node| shadow.replaced_ids.contains(&node.id));
    }
    for &path in stat {
        if shadow.paths.insert(path.to_owned()) {
            shadow.stat_paths.insert(path.to_owned());
        }
    }
    Ok(())
}
