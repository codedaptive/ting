use std::collections::{BTreeMap, HashSet};

use shared::{resurrect_ref_from_dropped_edge, UnresolvedReference};

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn reopened_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    paths: &[&str],
) -> Result<Vec<UnresolvedReference>, StoreError> {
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
    Ok(base.edges_out_of(&ids, &[])?.iter()
        .filter(|edge| shadow.hides_node(&edge.target) && held.contains(edge.target.as_str()))
        .filter_map(|edge| {
            let (path, language) = sources.get(&edge.source)?;
            resurrect_ref_from_dropped_edge(edge, path, *language)
        })
        .collect())
}
