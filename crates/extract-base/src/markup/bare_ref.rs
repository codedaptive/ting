//! `bare_ref`: the `{ fromNodeId, referenceName, referenceKind, line, column }` reference the fork's MyBatis and
//! Liquid extractors write.

use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

/// The reference from `from` to `name` of `kind` at `line` (1-based) and `column`, with no file path, language,
/// candidates or row id (the fork's object literals set none of them).
pub fn bare_ref(from: &str, name: String, kind: EdgeKind, line: u32, column: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.to_string(),
        reference_name: name,
        reference_kind: ReferenceKind::Edge(kind),
        line,
        column,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}
