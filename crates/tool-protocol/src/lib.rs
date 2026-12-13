//! Calls, wire values and interfaces shared by tools and their hosts.

mod cli_command;
mod context;
#[cfg(feature = "contracts")]
pub mod contracts;
mod fresh_sync;
mod paths;
mod savings_session;
mod session_call;
mod tool;
mod tool_result;

pub use cli_command::{
    CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, CliIndexGate,
};
pub use context::{ProjectHandle, Projects, RepoAnchor, ToolListing};
pub use fresh_sync::{FreshSync, FreshSyncError, FreshSyncRace};
pub use paths::{PathsSync, RefusalReason, RefusedPath};
pub use savings_session::SavingsSession;
pub use session_call::SessionCall;
pub use tool::{Tool, ToolCall};
pub use tool_result::{ToolContent, ToolResult};
