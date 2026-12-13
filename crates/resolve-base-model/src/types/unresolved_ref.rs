//! `UnresolvedRef`: a reference ready to resolve, its file and language filled in.

use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use crate::context::ResolutionContext;
use ::shared_model::UnresolvedReference;

/// An unresolved reference as the resolver sees it (the fork's `UnresolvedRef`): unlike the extractor's
/// `UnresolvedReference`, the file and language are always present.
#[derive(Debug, Clone, PartialEq)]
pub struct UnresolvedRef {
    /// Id of the node that contains the reference.
    pub from_node_id: String,
    /// The name being referenced.
    pub reference_name: String,
    /// What kind of reference it is.
    pub reference_kind: ReferenceKind,
    /// Line of the reference.
    pub line: u32,
    /// Column of the reference.
    pub column: u32,
    /// File where the reference occurs.
    pub file_path: String,
    /// Language of that file.
    pub language: Language,
    /// Qualified names it might resolve to.
    pub candidates: Option<Vec<String>>,
    /// The `unresolved_refs.id` when loaded from the database.
    pub row_id: Option<i64>,
    /// The tail a failed ref is parked under, when it is not the one its name gives.
    pub name_tail: Option<String>,
}

impl UnresolvedRef {
    /// Converts an extractor reference. A missing (or empty) `file_path` or a missing `language` is taken from the
    /// from-node; when that node is unknown they are `""` and `Language::Unknown`.
    pub fn from_reference(r: &UnresolvedReference, ctx: &dyn ResolutionContext) -> UnresolvedRef {
        let from = || ctx.get_node_by_id(&r.from_node_id);
        let file_path = match r.file_path.as_deref() {
            Some(path) if !path.is_empty() => path.to_string(),
            _ => from().map(|n| n.file_path).unwrap_or_default(),
        };
        let language = r
            .language
            .or_else(|| from().map(|n| n.language))
            .unwrap_or(Language::Unknown);
        UnresolvedRef {
            from_node_id: r.from_node_id.clone(),
            reference_name: r.reference_name.clone(),
            reference_kind: r.reference_kind,
            line: r.line,
            column: r.column,
            file_path,
            language,
            candidates: r.candidates.clone(),
            row_id: r.row_id,
            name_tail: None,
        }
    }
}
