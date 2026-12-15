//! Terraform block and reference hooks for the shared native tree-sitter walker (the fork's
//! `src/extraction/languages/terraform.ts`).

mod block_decl;
mod block_header;
mod describe_block;
mod emit_locals;
mod emit_module_providers_refs;
mod emit_module_wiring;
mod emit_provider_selection_ref;
mod emit_references_in_body;
mod emit_refs_options;
mod find_string_lit;
mod handle_declared_block;
mod push_ref;
mod read_block_header;
mod read_string_attr;
mod reference_tfvars_assignment;
mod string_lit_value;
mod terraform_extractor;
mod terraform_hooks;
mod terraform_language;
use block_decl::BlockDecl;
use block_header::BlockHeader;
use describe_block::describe_block;
use emit_locals::emit_locals;
use emit_module_providers_refs::emit_module_providers_refs;
use emit_module_wiring::emit_module_wiring;
use emit_provider_selection_ref::emit_provider_selection_ref;
use emit_references_in_body::emit_references_in_body;
use emit_refs_options::EmitRefsOptions;
use find_string_lit::find_string_lit;
use handle_declared_block::handle_declared_block;
use push_ref::push_ref;
use read_block_header::read_block_header;
use read_string_attr::read_string_attr;
use reference_tfvars_assignment::reference_tfvars_assignment;
use string_lit_value::string_lit_value;
pub use terraform_extractor::TerraformExtractor;

use crate::expressions::{collect_references, provider_selection_from_expr};
use extract_base::tree_sitter::named_child_of_kind;

mod expressions;
