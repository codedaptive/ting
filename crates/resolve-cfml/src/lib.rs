//! Cfml for reference resolution.

mod cfml_component_path;
mod cfml_components_named;
mod match_cfml_component;
mod match_cfml_constructed_call;
mod match_cfml_include;
mod match_lua_require;

pub use match_cfml_component::match_cfml_component;
pub use match_cfml_include::match_cfml_include;
pub use match_lua_require::match_lua_require;

mod language;
pub use language::CfmlResolver;
mod cfml_exact_name_filter;
mod is_cfml_method_in_scope;
mod cfml_chain;
mod cfml_component_files;
