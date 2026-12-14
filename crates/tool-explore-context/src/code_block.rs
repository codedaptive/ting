//! A source block and the symbol it describes.
use shared_model::{Language, Node};
#[derive(Clone, Debug)]
pub struct CodeBlock {
    pub content: String,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub language: Language,
    pub node: Option<Node>,
}
