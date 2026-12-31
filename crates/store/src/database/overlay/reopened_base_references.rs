use std::collections::{BTreeMap, HashSet};

use shared::{resurrect_ref_from_dropped_edge, UnresolvedReference};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;

pub(in crate::database) fn reopened_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    paths: &[&str],
) -> Result<(Vec<EdgeKey>, Vec<UnresolvedReference>), StoreError> {
    let mut sources = BTreeMap::new();
    for &path in paths {
        for node in base.nodes_by_file(path)? {
            sources.insert(node.id, (node.file_path, node.language));
        }
    }
    let returned: HashSet<_> = paths.iter().copied().collect();
    let held: HashSet<_> = shadow.nodes.iter()
        .filter(|node| !returned.contains(node.file_path.as_str()))
        .map(|node| node.id.as_str())
        .collect();
    let ids: Vec<_> = sources.keys().map(String::as_str).collect();
    let (mut hidden, mut reopened) = (Vec::new(), Vec::new());
    for edge in base.edges_out_of(&ids, &[])? {
        let unpaired = !shadow.layer_by_base.contains_key(&edge.target);
        if !(shadow.hides_node(&edge.target) && held.contains(edge.target.as_str()) && unpaired) {
            continue;
        }
        hidden.push(EdgeKey::from(&edge));
        let Some((path, language)) = sources.get(&edge.source) else { continue };
        if let Some(reference) = resurrect_ref_from_dropped_edge(&edge, path, *language) {
            reopened.push(reference);
        }
    }
    Ok((hidden, reopened))
}
