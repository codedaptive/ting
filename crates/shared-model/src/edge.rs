//! `Edge`: a relationship between two nodes.

use serde::{Deserialize, Serialize};

use super::edge_kind::EdgeKind;
use super::provenance::Provenance;

/// An edge between two nodes, by node id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    /// Source node id.
    pub source: String,
    /// Target node id.
    pub target: String,
    /// The kind of relationship.
    pub kind: EdgeKind,
    /// Additional context about the relationship.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
    /// Line where the relationship occurs (a call site, say).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Column where the relationship occurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    /// How this edge was created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
}
