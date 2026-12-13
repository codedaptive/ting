//! `has_toml_ccting_entry`: whether Codex's `config.toml` text defines the `ccting` entry.

use super::entry_path::ENTRY_PATH;
use super::key_line::key_line;
use super::line_kind::LineKind;
use super::line_kinds::line_kinds;
use super::table_header::table_header;

/// True when the text defines `mcp_servers.ccting` in any form TOML reads: a table header whose key path starts
/// with it (its subtables too), a key line whose full path (the current table's path, then its dotted key) starts
/// with it, or a root-level `mcp_servers = {...}` inline table, which no header can extend. Keys under an
/// array-of-tables header `[[ ... ]]` never count. Lines inside a multi-line array, inline table or string are part
/// of their value, never headers or keys (as `line_kinds` reads them). The text is not validated as TOML.
pub fn has_toml_ccting_entry(text: &str) -> bool {
    let mut table = Some(Vec::new());
    for (line, kind) in text.lines().zip(line_kinds(text.lines())) {
        match kind {
            LineKind::Value => {}
            LineKind::Header => {
                table = table_header(line);
                if table.as_deref().is_some_and(is_entry_path) {
                    return true;
                }
            }
            LineKind::Plain => {
                if let (Some(table), Some((keys, value))) = (&table, key_line(line)) {
                    let full: Vec<String> = table.iter().cloned().chain(keys).collect();
                    if is_entry_path(&full) || (full == ["mcp_servers"] && value.starts_with('{')) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn is_entry_path(keys: &[String]) -> bool {
    keys.get(..ENTRY_PATH.len()).is_some_and(|head| head == ENTRY_PATH)
}
