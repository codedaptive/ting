//! CLI: the command line. `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the MCP server an agent
//! launches for itself (the proxy to the machine server, the machine server itself, or a direct session),
//! `botlink`, one MCP operation per process for agents that cannot hold an MCP connection,
//! `worktree-hook`, the worktree PreToolUse hook, and `builder`, the index builder process the server starts.

pub use cli_dispatch::run;
pub use cli_registry as registry;
pub use cli_routes::{run_cwd_command, run_install};
