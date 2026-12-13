//! Run a single MCP operation over an open transport.

mod bot_call;
mod bot_exit;
mod bot_failure;
mod bot_frame;
mod bot_list;
mod bot_outcome;
mod bot_ping;
mod bot_reply_result;
mod bot_rpc;
mod bot_transport;
mod is_tool_error;
mod read_rpc_frame;

pub use bot_call::bot_call;
pub use bot_exit::BotExit;
pub use bot_failure::bot_failure;
pub use bot_frame::bot_frame;
pub use bot_list::bot_list;
pub use bot_outcome::BotOutcome;
pub use bot_ping::bot_ping;
pub use bot_reply_result::bot_reply_result;
pub use bot_rpc::bot_rpc;
pub use bot_transport::BotTransport;
pub use is_tool_error::is_tool_error;
pub use read_rpc_frame::read_rpc_frame;
