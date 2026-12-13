//! `FailedRef`: a failed unresolved reference, with its from-node's span (fork store.ts `FailedRef`).

/// A failed `unresolved_refs` row: the evidence of the unresolved-reference check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedRef {
    /// The reference's last name (`cross_target` of `other_crate::cross_target`).
    pub name_tail: String,
    /// The reference as written.
    pub reference_name: String,
    /// The reference's kind (`calls`, `references`, ...).
    pub reference_kind: String,
    /// The language of the file the reference is in.
    pub language: String,
    /// The file the reference is in.
    pub path: String,
    /// The reference's line.
    pub line: u32,
    /// The id of the node the reference is made from.
    pub from_node: String,
    /// That node's file.
    pub from_path: String,
    /// That node's first line.
    pub from_start: u32,
    /// That node's last line.
    pub from_end: u32,
    /// That node's start column.
    pub from_start_column: u32,
    /// That node's end column.
    pub from_end_column: u32,
}
