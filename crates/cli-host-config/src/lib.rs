//! Apply tracked changes to harness configuration files.

mod wire_json_mcp;
mod wire_toml_mcp;

pub use wire_json_mcp::wire_json_mcp;
pub use wire_toml_mcp::wire_toml_mcp;
