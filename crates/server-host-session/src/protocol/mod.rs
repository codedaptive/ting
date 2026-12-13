//! Line-based protocol serving and server session dispatch.

mod absolute_param;
mod builder_write_answer;
pub mod frame_awaits_reply;
mod needs_builder_ensure;
mod seed_worktree_index_in;
pub mod serve_lines;
mod session;
mod session_cli_command;
mod session_cli_tool_call;
mod session_dispatch;
mod session_handle_line;
mod session_index_write;
mod session_project_register;
mod session_tools_call;
pub use frame_awaits_reply::frame_awaits_reply;
pub use serve_lines::serve_lines;
pub use session::Session;
#[cfg(feature = "test-support")]
pub mod session_builder_support_tests;
