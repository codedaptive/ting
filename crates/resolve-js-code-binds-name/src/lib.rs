//! Js code binds name for reference resolution.

mod chain_ends;
mod closes_list;
mod group_end;
mod group_ends;
mod js_binding_encloses_reference;
mod js_block_end;
mod js_body_end;
mod js_code_binds_name;
mod js_declares_name;
mod js_for_statement_open_at_end;
mod js_function_code_through;
mod js_name_sites;
mod js_parameter_list_matches;
mod js_parameter_list_names;
mod list_match_end;
mod list_rest_ends;
mod list_scan;
mod param_part;
mod stripped_function;

pub use js_binding_encloses_reference::js_binding_encloses_reference;
pub use js_code_binds_name::js_code_binds_name;
