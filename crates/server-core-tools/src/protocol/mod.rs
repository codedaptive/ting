//! The MCP protocol of one session: JSON-RPC 2.0 lines in, answers out (`initialize`, `tools/list`,
//! `tools/call`, `ccting/releaseProject`, `ccting/indexWrite`, `ccting/cliToolCall`,
//! `ccting/cliCommand` and the probes), and the tool registry tool implementations plug into through `Tool`
//! and CLI-only commands through `CliCommand`.

mod cli_command;
mod cli_index_gate;
pub mod insert_bounded;
mod session_call;
mod tool;
mod tool_call;
mod tool_registry;
mod tool_registry_definitions;
pub use cli_command::CliCommand;
pub use cli_command::CliCommandCall;
pub use cli_index_gate::CliIndexGate;
pub use session_call::SessionCall;
pub use tool::Tool;
pub use tool_call::ToolCall;
pub use tool_registry::ToolRegistry;
#[cfg(feature = "test-support")]
pub mod fake_tool;
pub use server_core_fresh::protocol::*;
pub use server_core_wire::protocol::*;
