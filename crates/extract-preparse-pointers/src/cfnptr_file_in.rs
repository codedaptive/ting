//! `CfnptrFileIn`: one file's input to the cfnptr sweep.

use super::CfnptrStructIn;

/// One C file for the sweep (upstream's `CfnptrFileIn`): its raw text, exactly as read from disk, and the extents
/// of its struct nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfnptrFileIn {
    pub text: String,
    pub structs: Vec<CfnptrStructIn>,
}
