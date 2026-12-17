//! Nix binding, function, inherit and apply hooks for the shared native tree-sitter walker
//! (fork 4fdda779 src/extraction/languages/nix.ts).

mod callee_name;
mod curried_params_and_body;
mod direct_callee_name;
mod emit_apply_call;
mod first_apply_argument;
mod format_function_signature;
mod handle_apply_expression;
mod handle_binding;
mod handle_function_expression;
mod handle_inherit;
mod inherited_attrs;
mod is_call_package_name;
mod is_returned_attrset_member;
mod nix_extractor;
mod nix_hooks;
mod nix_language;
mod unwrap_variable_expression;
use callee_name::callee_name;
use curried_params_and_body::curried_params_and_body;
use direct_callee_name::direct_callee_name;
use emit_apply_call::emit_apply_call;
use first_apply_argument::first_apply_argument;
use format_function_signature::format_function_signature;
use handle_apply_expression::handle_apply_expression;
use handle_binding::handle_binding;
use handle_function_expression::handle_function_expression;
use handle_inherit::handle_inherit;
use inherited_attrs::inherited_attrs;
use is_call_package_name::is_call_package_name;
use is_returned_attrset_member::is_returned_attrset_member;
pub use nix_extractor::NixExtractor;
use unwrap_variable_expression::unwrap_variable_expression;

use imports::{emit_file_import, emit_module_list_imports, static_import_path};
use shared_text::trim_js_whitespace as js_trimmed;

mod imports;
