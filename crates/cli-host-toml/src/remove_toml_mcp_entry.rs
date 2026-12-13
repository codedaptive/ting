//! `remove_toml_mcp_entry`: take our `ccting` entry out of Codex's `config.toml` text.

use super::entry_path::ENTRY_PATH;
use super::line_kind::LineKind;
use super::line_kinds::line_kinds;
use super::string_line::string_line;
use super::table_header::table_header;
use cli_host_manifest::McpWiring;

/// `text` without the entry and the one blank line before it, if there is one. The entry is the table header whose
/// key path is exactly `mcp_servers.ccting` (read as `table_header` reads it; a subtable never matches) up to the
/// next line outside a multi-line value that starts with `[` after trimming, or the end. The header and the
/// identifying line count only outside a multi-line value, as `line_kinds` reads them. The identifying line is
/// `command = "<command>"` for a `Stdio` wiring and `url = "<url>"` for an `Http` one. None when there is no such
/// table or no line of it outside a value is `ours`'s identifying line.
pub fn remove_toml_mcp_entry(text: &str, ours: &McpWiring) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let kinds = line_kinds(lines.iter().copied());
    let start = (0..lines.len())
        .find(|&i| kinds[i] == LineKind::Header && table_header(lines[i]).is_some_and(|keys| keys == ENTRY_PATH))?;
    let end = (start + 1..lines.len()).find(|&i| kinds[i] == LineKind::Header).unwrap_or(lines.len());
    let identity = match ours {
        McpWiring::Stdio { command } => string_line("command", command),
        McpWiring::Http { url } => string_line("url", url),
    };
    if !(start + 1..end).any(|i| kinds[i] == LineKind::Plain && lines[i].trim() == identity) {
        return None;
    }
    let from = if start > 0 && lines[start - 1].trim().is_empty() { start - 1 } else { start };
    Some(lines[..from].iter().chain(&lines[end..]).copied().collect())
}
