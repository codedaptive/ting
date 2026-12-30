use std::collections::{HashMap, HashSet};

use super::super::move_below::SourcedEdge;
use super::move_views::MoveViews;
use ::shared::{resurrect_ref_from_dropped_edge, Edge, Node};
use ::store::layer_file::LayerFileReads;
use ::store::{EdgeKey, OverlayBase, ReferenceKey, Store, StoreError};

pub(super) fn held_edges(
    copy: &Store,
    below_then: &dyn OverlayBase,
    views: &MoveViews,
) -> Result<Vec<SourcedEdge>, StoreError> {
    let hidden = copy.hides()?;
    let edge_keys: HashSet<_> = hidden.hidden_edges.into_iter().collect();
    let edge_sources: HashSet<_> = edge_keys.iter().map(|key| key.source.as_str()).collect();
    let mut sources = edge_sources.clone();
    sources.extend(hidden.hidden_references.iter().map(|key| key.from_node_id.as_str()));
    let mut nodes = HashMap::new();
    for node in views.before.values().flatten() {
        if views.held.contains_key(&node.file_path) || sources.contains(node.id.as_str()) {
            nodes.insert(node.id.as_str(), node);
        }
    }
    let missing: Vec<_> = sources.into_iter().filter(|id| !nodes.contains_key(id)).collect();
    let inherited = below_then.nodes_by_ids(&missing)?;
    nodes.extend(inherited.iter().map(|node| (node.id.as_str(), node)));

    let mut references: HashSet<_> = hidden.hidden_references.into_iter().collect();
    for edge in below_then.edges_out_of(&edge_sources.into_iter().collect::<Vec<_>>(), &[])? {
        if edge_keys.contains(&EdgeKey::from(&edge)) {
            references.extend(nodes.get(edge.source.as_str()).and_then(|source| reference_key(&edge, source)));
        }
    }
    let local: &dyn OverlayBase = copy;
    let sources: Vec<_> = nodes.keys().copied().collect();
    Ok(local.edges_out_of_with_ids(&sources)?.into_iter()
        .filter_map(|(_, edge)| {
            let source = nodes.get(edge.source.as_str())?;
            if !views.held.contains_key(&source.file_path) && !references.contains(&reference_key(&edge, source)?) {
                return None;
            }
            Some(SourcedEdge { edge, file: source.file_path.clone(), language: source.language })
        })
        .collect())
}

fn reference_key(edge: &Edge, source: &Node) -> Option<ReferenceKey> {
    if edge.metadata.as_ref()?.get("synthesizedBy").is_some_and(|by| !by.is_null()) {
        return None;
    }
    resurrect_ref_from_dropped_edge(edge, &source.file_path, source.language).as_ref().map(ReferenceKey::from)
}
