//! The Razor and Blazor extractor: the fork's `RazorExtractor` (`src/extraction/razor-extractor.ts`).
//!

mod blazor_builtin_components;
mod extract_razor;
mod match_brace;
mod razor_block_refs;
mod razor_code_blocks;
mod razor_directive_refs;
mod razor_script_refs;
mod razor_tag_refs;
mod script;
mod type_names;
pub(crate) use blazor_builtin_components::BLAZOR_BUILTIN_COMPONENTS;
pub use extract_razor::extract_razor;
pub(crate) use type_names::last_segment;
pub(crate) use match_brace::match_brace;
pub(crate) use razor_block_refs::razor_block_refs;
pub(crate) use razor_code_blocks::razor_code_blocks;
pub(crate) use razor_directive_refs::razor_directive_refs;
pub(crate) use razor_script_refs::razor_script_refs;
pub(crate) use razor_tag_refs::razor_tag_refs;
pub(crate) use type_names::type_names;
