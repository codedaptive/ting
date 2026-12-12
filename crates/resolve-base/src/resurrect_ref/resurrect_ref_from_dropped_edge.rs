//! `resurrect_ref_from_dropped_edge`: the reference behind an edge whose target is going away.

use ::shared::Edge;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

/// Resurrect a resolution edge about to be dropped (its target symbol was removed or renamed, or its whole file
/// deleted) as the ORIGINAL unresolved reference that created it, read from the `refName` and `refKind` stamp
/// `create_edges` writes into edge metadata. The caller inserts it as pending: the same sync's resolution sweep
/// rebinds it to an alternative definition if one exists, or parks it as failed where a later retry finds it if the
/// symbol reappears. A `refKind` stamp that names no reference kind falls back to the edge's own kind (the fork
/// passes the text through; the types here cannot hold it). `source_file_path` and `source_language` are the edge's
/// source node's file and language.
///
/// `None` (drop silently) for an edge without a `refName` stamp (created before the stamp existed, or synthesized):
/// rebuilding a reference from the target's plain node name would strip the receiver or qualifier the original text
/// carried (`h.greet` becomes `greet`) and could rebind somewhere a full re-index never would. Silent beats wrong.
pub fn resurrect_ref_from_dropped_edge(
    edge: &Edge,
    source_file_path: &str,
    source_language: Language,
) -> Option<UnresolvedReference> {
    let metadata = edge.metadata.as_ref()?;
    let name = metadata
        .get("refName")?
        .as_str()
        .filter(|n| !n.is_empty())?;
    let kind = metadata
        .get("refKind")
        .and_then(|k| k.as_str())
        .and_then(|k| k.parse::<ReferenceKind>().ok())
        .unwrap_or(ReferenceKind::Edge(edge.kind));
    Some(UnresolvedReference {
        from_node_id: edge.source.clone(),
        reference_name: name.to_string(),
        reference_kind: kind,
        line: edge.line.unwrap_or(0),
        column: edge.column.unwrap_or(0),
        file_path: Some(source_file_path.to_string()),
        language: Some(source_language),
        candidates: None,
        row_id: None,
        ..Default::default()
    })
}
