use crate::ExtractCancel;
use extract_base_positions::PositionLayer;
use shared_model::{ExtractionResult, Visibility};

/// The file, current owners and output visible to a language hook.
pub struct WalkState<'a> {
    pub file_path: &'a str,
    pub source: &'a str,
    pub layer: &'a PositionLayer,
    pub result: ExtractionResult,
    pub node_stack: Vec<String>,
    pub cancel: &'a ExtractCancel,
}

/// Fields a hook can supply when it creates a symbol.
#[derive(Default)]
pub struct NodeExtra {
    pub qualified_name: Option<String>,
    pub docstring: Option<String>,
    pub signature: Option<String>,
    pub visibility: Option<Visibility>,
    pub is_exported: Option<bool>,
    pub is_async: Option<bool>,
    pub is_static: Option<bool>,
    pub is_abstract: Option<bool>,
    pub decorators: Option<Vec<String>>,
    pub type_parameters: Option<Vec<String>>,
    pub return_type: Option<String>,
}
