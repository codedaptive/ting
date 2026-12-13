//! Edit Ting’s entry in a JSON MCP configuration.

mod add_json_http_entry;
mod add_json_mcp_entry;
mod has_json_ccting_entry;
mod name;
mod remove_json_mcp_entry;
mod servers;

pub use add_json_http_entry::add_json_http_entry;
pub use add_json_mcp_entry::add_json_mcp_entry;
pub use has_json_ccting_entry::has_json_ccting_entry;
pub use name::NAME;
pub use remove_json_mcp_entry::remove_json_mcp_entry;
