//! Shared support for server tool adapters, including project admission and path refusal.
//! Project-backed tools share `ProjectTool::call_with_answer` and `call_with_session_answer`, and the tools whose
//! answers replace reading (search, callers, node, explore) answer a session through `call_with_saved_answer`, which
//! adds the tokens-saved estimate; explore adds trusted listing text and per-session emission history after that
//! shared project admission.

mod admit_call_root;
mod call_data_folder;
#[cfg(feature = "test-support")]
pub mod index_root_fixture_tests;
mod not_indexed_text;
pub mod project_answer;
pub mod project_tool;
mod project_tool_answer_call;
mod project_tool_call;
mod project_tool_call_with_answer;
mod project_tool_call_with_saved_answer;
mod project_tool_call_with_session_answer;
mod refuse_path_argument;
mod refuse_sensitive_path;

pub use admit_call_root::admit_call_root;
pub use call_data_folder::call_data_folder;
pub use not_indexed_text::not_indexed_text;
pub use project_answer::ProjectAnswer;
pub use project_tool::ProjectTool;
pub use refuse_path_argument::refuse_path_argument;
pub use refuse_sensitive_path::refuse_sensitive_path;
