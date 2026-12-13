//! Edit Ting’s entry while preserving unrelated TOML.

mod add_toml_http_entry;
mod add_toml_mcp_entry;
mod append_block;
mod basic_string;
mod entry_path;
mod has_toml_ccting_entry;
mod header;
mod key_line;
mod key_path;
mod line_kind;
mod line_kinds;
mod remove_toml_mcp_entry;
mod string_line;
mod table_header;
mod value_lines;

pub use add_toml_http_entry::add_toml_http_entry;
pub use add_toml_mcp_entry::add_toml_mcp_entry;
pub use entry_path::ENTRY_PATH;
pub use has_toml_ccting_entry::has_toml_ccting_entry;
pub use remove_toml_mcp_entry::remove_toml_mcp_entry;
