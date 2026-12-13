//! `suspects`: its arguments (the target limit, the edges per target and the output format), its
//! definition, its answer, and the tool that serves it.

mod default_max_edges;
mod handle_suspects;
mod mcp_default_limit;
mod parse_edges;
mod parse_limit;
mod parse_refused;
mod parse_suspects_args;
mod run_suspects;
mod safe_integer;
mod suspects_args;
mod suspects_definition;
mod suspects_format;
mod suspects_parts;
mod suspects_tool;
mod suspects_tool_call;

pub use default_max_edges::DEFAULT_MAX_EDGES;
pub use handle_suspects::handle_suspects;
pub use mcp_default_limit::MCP_DEFAULT_LIMIT;
pub use parse_edges::parse_edges;
pub use parse_limit::parse_limit;
pub use parse_refused::ParseRefused;
pub use parse_suspects_args::parse_suspects_args;
pub use run_suspects::run_suspects;
pub use suspects_args::SuspectsArgs;
pub use suspects_definition::suspects_definition;
pub use suspects_format::SuspectsFormat;
pub use suspects_tool::SuspectsTool;
