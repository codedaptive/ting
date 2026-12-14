//! `IncomingUse`: one edge pointing at a checked node, with its source's span (fork store.ts `IncomingUse`).
//!
//! A plain data type, so it has no test; `store/incoming_uses_over_tests.rs` checks how it is filled, including
//! `recorded_line` and `column`.

use serde_json::{Map, Value};

/// Containment and export describe structure without calling the target.
pub const NOT_A_USE: [&str; 2] = ["contains", "exports"];

/// An edge pointing at a checked node, with what the orphan and guess rules read of its source and target.
#[derive(Debug, Clone, PartialEq)]
pub struct IncomingUse {
    /// The source node's id.
    pub source: String,
    /// The target node's id.
    pub target: String,
    /// The target's file (a Swift type's use may target another node of its group, in another file).
    pub target_path: String,
    /// The edge's kind (`calls`, `references`, ...).
    pub kind: String,
    /// The line of the use: the edge's recorded line, else the source node's first line.
    pub line: u32,
    /// The edge's own line as the index recorded it; None when it recorded none.
    pub recorded_line: Option<u32>,
    /// The edge's own column as the index recorded it; None when it recorded none.
    pub column: Option<u32>,
    /// The edge's metadata (`resolvedBy`, `confidence`), when it has any.
    pub metadata: Option<Map<String, Value>>,
    /// The source node's name.
    pub source_name: String,
    /// The source node's file.
    pub source_path: String,
    /// The source node's first line.
    pub source_start: u32,
    /// The source node's last line.
    pub source_end: u32,
    /// The source node's start column.
    pub source_start_column: u32,
    /// The source node's end column.
    pub source_end_column: u32,
}
