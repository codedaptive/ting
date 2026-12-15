//! `markup_ref`: a reference the SFC and Razor extractors find in markup themselves.

use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;

/// The reference from `from` to `name` of `kind` at `line` (1-based) and `column`, carrying `file_path` and
/// `language` as the fork's object literals do; no candidates, no row id.
pub fn markup_ref(
    from: &str,
    name: &str,
    kind: EdgeKind,
    line: u32,
    column: u32,
    file_path: &str,
    language: Language,
) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.to_string(),
        reference_name: name.to_string(),
        reference_kind: ReferenceKind::Edge(kind),
        line,
        column,
        file_path: Some(file_path.to_string()),
        language: Some(language),
        candidates: None,
        row_id: None,
        ..Default::default()
    }
}
