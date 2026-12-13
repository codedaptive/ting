//! `CfnptrStructIn`: one struct node's line extent, input to the cfnptr sweep.

/// A struct node of the file, by id and line extent (upstream's `CfnptrStructIn`). `end_line` already has the
/// caller's `endLine ?? startLine` applied; a `start_line` of 0 means the struct body is never parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfnptrStructIn {
    pub id: String,
    pub start_line: u32,
    pub end_line: u32,
}
