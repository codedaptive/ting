//! Erlang form and call hooks for the shared native tree-sitter walker.

mod collapsed_text;
mod erlang_call;
mod erlang_extractor;
mod erlang_fun_reference;
mod erlang_hooks;
mod erlang_import;
mod erlang_language;
mod erlang_mfa_call;
mod erlang_server_call;
mod erlang_static_call;
mod handle_app_resource;
mod handle_behaviour;
mod handle_fun_decl;
mod handle_pp_define;
mod handle_record_decl;
mod handle_type_alias;
mod named_arg_count;
mod preceding_spec;
use collapsed_text::collapsed_text;
use erlang_call::erlang_call;
pub use erlang_extractor::ErlangExtractor;
use erlang_fun_reference::erlang_fun_reference;
use erlang_import::erlang_import;
use erlang_mfa_call::erlang_mfa_call;
use erlang_server_call::erlang_server_call;
use erlang_static_call::erlang_static_call;
use handle_app_resource::handle_app_resource;
use handle_behaviour::handle_behaviour;
use handle_fun_decl::handle_fun_decl;
use handle_pp_define::handle_pp_define;
use handle_record_decl::handle_record_decl;
use handle_type_alias::handle_type_alias;
use named_arg_count::named_arg_count;
use preceding_spec::preceding_spec;

use extract_erlang_facts::{atom_text, read_module_facts, ErlangState};
