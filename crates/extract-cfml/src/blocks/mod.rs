//! Merge embedded CFScript and query results into their enclosing CFML file.

mod add_block_errors;
mod merge_query_refs;
mod merge_script_result;

use shared_model::{ExtractionResult, Language};

/// The enclosing file supplies the language and path for references from a delegated block.
pub struct BlockTarget<'a> {
    pub file_path: &'a str,
    pub language: Language,
    pub result: &'a mut ExtractionResult,
}

mod expressions;
pub use expressions::TagExpression;
