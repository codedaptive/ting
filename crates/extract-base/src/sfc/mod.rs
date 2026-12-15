//! Script blocks, markup and symbol ownership shared by single-file components.

mod covered_lines;
mod expression_calls;
mod extract_script_block;
mod fold_script_result;
mod markup_ref;
mod pascal_tag_refs;
mod script_block;
mod script_blocks;
mod script_fold;
mod sfc_file_node;
mod sfc_skeleton;
pub use covered_lines::covered_lines;
pub use expression_calls::expression_calls;
pub use extract_script_block::extract_script_block;
pub use fold_script_result::fold_script_result;
pub use markup_ref::markup_ref;
pub use pascal_tag_refs::pascal_tag_refs;
pub use script_block::ScriptBlock;
pub use script_blocks::script_blocks;
pub use script_fold::ScriptFold;
use sfc_file_node::sfc_file_node;
pub use sfc_skeleton::sfc_skeleton;
