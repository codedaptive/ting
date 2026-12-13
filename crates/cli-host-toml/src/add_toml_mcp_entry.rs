//! `add_toml_mcp_entry`: append the stdio form of the `ccting` entry to Codex's `config.toml` text.

use super::append_block::append_block;
use super::string_line::string_line;

/// `text` with the block running `command serve --mcp` appended, spaced as `append_block` spaces it.
pub fn add_toml_mcp_entry(text: &str, command: &str) -> String {
    append_block(text, &[&string_line("command", command), "args = [\"serve\", \"--mcp\"]"])
}
