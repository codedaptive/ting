//! `remove_mcp_entry`: take a recorded `ccting` MCP entry out of its config file.

use cli_host_harness::Harness;
use cli_host_json::remove_json_mcp_entry;
use cli_host_manifest::{ManifestItem, McpWiring};
use cli_host_toml::remove_toml_mcp_entry;
use serde_json::{json, Value};
use std::io::Write;

/// Removes the entry only while its command (a stdio record) or url (an HTTP record) is still the recorded one;
/// otherwise it is left and said on `out`. In a JSON file, an `mcpServers` object install added (`created_servers`)
/// is removed too once the entry was its last, the other keys keeping their order. A config file install created is
/// then deleted when nothing else is left in it; any other is written back with the entry gone. Codex's TOML is edited as text, so every other line stays as
/// it was; a JSON file is re-printed (2-space pretty) from its parsed value without the entry.
pub(super) fn remove_mcp_entry(item: &ManifestItem, out: &mut dyn Write) -> Result<(), String> {
    let path = &item.path;
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let ours = McpWiring::of_item(item);
    let rest = if item.harness == Some(Harness::Codex) {
        remove_toml_mcp_entry(&text, &ours).map(|rest| (rest.trim().is_empty(), rest))
    } else {
        let mut config: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        remove_json_mcp_entry(&mut config, &ours).then(|| {
            if item.created_servers {
                drop_empty_servers(&mut config);
            }
            let empty = config == json!({}) || config == json!({"mcpServers": {}});
            (empty, serde_json::to_string_pretty(&config).unwrap_or_default() + "\n")
        })
    };
    let fail = |e: std::io::Error| format!("cannot update {}: {e}", path.display());
    match rest {
        None => {
            let _ = writeln!(out, "skipped MCP entry in {}: changed since install", path.display());
        }
        Some((true, _)) if item.created_file => {
            std::fs::remove_file(path).map_err(fail)?;
            let _ = writeln!(out, "removed {}", path.display());
        }
        Some((_, rest)) => {
            std::fs::write(path, rest).map_err(fail)?;
            let _ = writeln!(out, "removed the ccting entry from {}", path.display());
        }
    }
    Ok(())
}

/// Removes `mcpServers` when it is an empty object, keeping the other keys in their order.
fn drop_empty_servers(config: &mut Value) {
    let Some(object) = config.as_object_mut() else { return };
    if object.get("mcpServers") == Some(&json!({})) {
        object.shift_remove("mcpServers");
    }
}
