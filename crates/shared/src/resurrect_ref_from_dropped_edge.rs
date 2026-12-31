use crate::{Edge, Language, ReferenceKind, UnresolvedReference};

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
    })
}
