//! The core entries of one answer, in either of its forms.
use std::collections::BTreeSet;

use crate::answer_json::answer_json;
use crate::core_entry::CoreEntry;
use crate::json_core_entries::json_core_entries;
use crate::mcp_text_entries::mcp_text_entries;

/// The (symbol, file, line) entries `text` shows: from its JSON when it holds JSON (json_core_entries), else from
/// its MCP text (mcp_text_entries), each `line` read as a number.
pub fn core_entries(text: &str) -> BTreeSet<CoreEntry> {
    if let Some(json) = answer_json(text) {
        return json_core_entries(&json);
    }
    mcp_text_entries(text).iter().filter_map(|e| Some(CoreEntry {
        symbol: e["name"].as_str()?.into(),
        file: e["filePath"].as_str()?.into(),
        line: e["line"].as_str()?.parse().ok()?,
    })).collect()
}
