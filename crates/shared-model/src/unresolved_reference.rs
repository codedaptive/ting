//! `UnresolvedReference`: a reference the extractor could not resolve to a node yet.

use serde::{Deserialize, Serialize};

use super::edge_kind::EdgeKind;
use super::language::Language;
use super::reference_kind::ReferenceKind;

/// A reference that could not be resolved during extraction; the resolver links it later.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnresolvedReference {
    /// Id of the node that contains the reference.
    pub from_node_id: String,
    /// The name being referenced.
    pub reference_name: String,
    /// What kind of reference it is (call, type, import, and so on).
    pub reference_kind: ReferenceKind,
    /// Line of the reference.
    pub line: u32,
    /// Column of the reference.
    pub column: u32,
    /// File where the reference occurs (denormalized for speed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    /// Language of that file (denormalized for speed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    /// Qualified names it might resolve to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<String>>,
    /// The `unresolved_refs.id` when the reference was loaded from the database. Post-pass cleanup (delete on resolve,
    /// park as failed) targets exactly this row; without it cleanup falls back to deleting by (from node, name, kind),
    /// which also removes sibling rows (the same caller calling the same callee at other lines) that a later batch
    /// has not attempted yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row_id: Option<i64>,
}

impl Default for UnresolvedReference {
    fn default() -> Self {
        Self {
            from_node_id: String::new(),
            reference_name: String::new(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 0,
            column: 0,
            file_path: None,
            language: None,
            candidates: None,
            row_id: None,
        }
    }
}
