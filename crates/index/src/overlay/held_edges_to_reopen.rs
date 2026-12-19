use std::collections::{BTreeSet, HashMap};

use ::shared::{resurrect_ref_from_dropped_edge, Edge, Node, Provenance, UnresolvedReference};
use ::store::EdgeKey;

pub(super) fn held_edges_to_reopen(
    sources: &[Node],
    edges: Vec<Edge>,
    target_files: &HashMap<String, String>,
    held: &BTreeSet<String>,
    base_changed: &BTreeSet<String>,
) -> (Vec<EdgeKey>, Vec<UnresolvedReference>) {
    let source_of: HashMap<&str, &Node> = sources.iter().map(|n| (n.id.as_str(), n)).collect();
    edges
        .into_iter()
        .filter(|edge| edge.provenance != Some(Provenance::Heuristic))
        .filter(|edge| match target_files.get(&edge.target) {
            Some(file) => base_changed.contains(file) && !held.contains(file),
            None => true,
        })
        .filter_map(|edge| {
            let source = source_of.get(edge.source.as_str())?;
            let reference = resurrect_ref_from_dropped_edge(&edge, &source.file_path, source.language)?;
            Some((EdgeKey::from(&edge), reference))
        })
        .unzip()
}
