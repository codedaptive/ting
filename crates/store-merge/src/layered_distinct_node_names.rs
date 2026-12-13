use shared::Edge;
use shared::FileRecord;
use shared::UnresolvedReference;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_shadow::every_reference_kind;
use store_shadow::ShadowedReads;
use store_shadow::Stack;
use store_graph_adapter::native::OverlayBase;
use store_types::EdgeKey;
use store_types::ReferenceKey;

/// The distinct names of the stack's node rows, each once, in ascending byte order: the overlay's names, and the
/// base's names that keep at least one base node row the overlay does not leave out (`hides_node_row`). Only a
/// name of a hidden or replaced base node (`ShadowedReads::nodes`, `replaced`) can lose its last row, so only
/// those names are checked against the base's nodes of that name.
pub fn layered_distinct_node_names(layer: &Stack) -> Result<Vec<String>, StoreError> {
    let shadow = layer.shadowed_reads()?;
    let hidden: HashSet<&str> = shadow.nodes.iter().chain(&shadow.replaced).map(|node| node.name.as_str()).collect();
    let mut names: BTreeSet<String> = layer.overlay.distinct_node_names()?.into_iter().collect();
    for name in layer.base.distinct_node_names()? {
        if names.contains(&name) {
            continue;
        }
        let visible = !hidden.contains(name.as_str())
            || layer.base.nodes_by_name(&name)?.iter().any(|node| !shadow.hides_node_row(&node.id));
        if visible {
            names.insert(name);
        }
    }
    Ok(names.into_iter().collect())
}

/// What a merged count subtracts from the base's and overlay's counts. Every row is read from the base through
/// `IndexRead`, so it is a row the base's own answer shows. Made by `LayeredStore::hidden_rows`.
pub struct HiddenRows {
    /// Base edges with a hidden endpoint or an overridden key, once each.
    pub edges: Vec<Edge>,
    /// Base files at shadowed paths.
    pub files: Vec<FileRecord>,
    /// Pending base references from hidden nodes or with an overridden key.
    pub pending_references: usize,
    /// Overlay edges whose key a visible base edge holds: the stack answers those once, as the base's.
    pub duplicate_edges: Vec<Edge>,
}

/// The `HiddenRows` of `shadow` over this layer's base and overlay.
pub fn hidden_rows(layer: &Stack, shadow: &ShadowedReads) -> Result<HiddenRows, StoreError> {
    let base = &*layer.base;
    let ids: Vec<&str> = shadow.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut edges: HashMap<EdgeKey, Edge> = HashMap::new();
    for edge in base.edges_out_of(&ids, &[])?.into_iter().chain(base.edges_into(&ids, &[])?) {
        edges.entry(EdgeKey::from(&edge)).or_insert(edge);
    }
    for key in &shadow.edge_overrides {
        if let Some(edge) = base.edges_out(&key.source, &[key.kind])?.into_iter().find(|e| EdgeKey::from(e) == *key) {
            edges.entry(key.clone()).or_insert(edge);
        }
    }
    let mut files = Vec::new();
    for path in &shadow.paths {
        files.extend(base.file_by_path(path)?);
    }
    Ok(HiddenRows {
        edges: edges.into_values().collect(),
        files,
        pending_references: pending_count(base, &hidden_references(base, shadow)?)?,
        duplicate_edges: crate::duplicate_edges(layer, shadow)?,
    })
}

/// The overlay's edges whose key a base edge `shadow` does not hide holds. Only the base edges out of the
/// overlay edges' sources can share a key with them, so only those are read.
pub fn duplicate_edges(layer: &Stack, shadow: &ShadowedReads) -> Result<Vec<Edge>, StoreError> {
    let overlay = layer.overlay.edges_of_kind(&[])?;
    let sources: HashSet<&str> = overlay.iter().map(|edge| edge.source.as_str()).collect();
    let sources: Vec<&str> = sources.into_iter().collect();
    let visible: HashSet<EdgeKey> = layer
        .base
        .edges_out_of(&sources, &[])?
        .iter()
        .filter(|edge| !shadow.hides_edge(edge))
        .map(EdgeKey::from)
        .collect();
    Ok(overlay.into_iter().filter(|edge| visible.contains(&EdgeKey::from(edge))).collect())
}

/// Every base reference `shadow` hides, once each (by row id).
fn hidden_references(base: &dyn OverlayBase, shadow: &ShadowedReads) -> Result<Vec<UnresolvedReference>, StoreError> {
    let every_kind = every_reference_kind();
    let mut found: HashMap<Option<i64>, UnresolvedReference> = HashMap::new();
    for node in &shadow.nodes {
        found.extend(base.references_from(&node.id, &every_kind)?.into_iter().map(|r| (r.row_id, r)));
    }
    for key in &shadow.reference_overrides {
        let rows = base.references_from(&key.from_node_id, &[key.reference_kind])?;
        found.extend(rows.into_iter().filter(|r| ReferenceKey::from(r) == *key).map(|r| (r.row_id, r)));
    }
    Ok(found.into_values().collect())
}

/// How many of `references` are pending: a reference is pending when the base's first pending row after the id just
/// below its own is itself.
fn pending_count(base: &dyn OverlayBase, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
    let mut pending = 0;
    for id in references.iter().filter_map(|reference| reference.row_id) {
        if base.pending_references_after(id - 1, 1, None)?.first().and_then(|r| r.row_id) == Some(id) {
            pending += 1;
        }
    }
    Ok(pending)
}
