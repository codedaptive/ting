//! Solidity declaration, naming, metadata and import hooks for the shared native tree-sitter walker.

mod fallback_receive_name;
mod handle_container;
mod handle_member_declaration;
mod handle_struct_or_enum;
mod inheritance_ancestors;
mod solidity_extractor;
mod solidity_hooks;
mod solidity_import;
mod solidity_language;
mod solidity_metadata;
mod solidity_signature;
use fallback_receive_name::fallback_receive_name;
use handle_container::handle_container;
use handle_member_declaration::handle_member_declaration;
use handle_struct_or_enum::handle_struct_or_enum;
use inheritance_ancestors::inheritance_ancestors;
use shared_text::trim_js_whitespace as js_trimmed;
pub use solidity_extractor::SolidityExtractor;
use solidity_import::solidity_import;
use solidity_signature::solidity_signature;
