//! `CfnptrStructOut`: one struct node's fields as the cfnptr sweep found them.

use super::CfnptrField;

/// The fields of one input struct (upstream's `CfnptrStructOut`). `parsed` is false when the body never parsed (a
/// zero start line, no `{`, or unbalanced braces); `fields` is then empty, and the fork's synthesizer records
/// nothing for that struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfnptrStructOut {
    pub id: String,
    pub parsed: bool,
    pub fields: Vec<CfnptrField>,
}
