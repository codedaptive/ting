//! The tool of Xiu's C1 `module_path` (server spec rule 62): its definition, its answer read in one state
//! of the index, and the tool that serves it; also the pieces C2 shares with it (`in_one_state`, `inside_root`,
//! `unsupported`, `unsupported_json`).

mod answer_module_path;
mod handle_module_path;
mod in_one_state;
mod inside_root;
mod module_path_definition;
mod module_path_json;
mod module_path_tool;
mod module_path_tool_call;
pub use answer_module_path::answer_module_path;
pub use handle_module_path::handle_module_path;
pub(crate) use in_one_state::in_one_state;
pub(crate) use inside_root::inside_root;
pub use module_path_definition::module_path_definition;
pub use module_path_json::module_path_json;
pub use module_path_tool::ModulePathTool;
pub(crate) use in_one_state::unsupported;
pub(crate) use in_one_state::unsupported_json;
mod other_language;
