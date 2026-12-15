//! `wire_json_mcp`: add the `ccting` MCP entry to a JSON config (Claude's, Cursor's).

use cli_install_data::McpWiring;
use cli_host_manifest::{create_dirs, InstallManifest, ItemKind, ManifestItem, record_item, recorded_item};
use cli_host_harness::Harness;
use cli_host_json::{add_json_http_entry, add_json_mcp_entry, has_json_ccting_entry, remove_json_mcp_entry, NAME};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

/// Sets `mcpServers.ccting` in `path` to `wiring`, keeping every other key in its order, and writes the file back
/// pretty-printed: a `Stdio` wiring runs its command with `serve --mcp`, an `Http` one reaches its url sending
/// `headers` (a `Stdio` wiring sends none, so they are not written). An entry already there is replaced only when install recorded it and it still has the
/// recorded command (a stdio record) or url (an HTTP record), so a recorded stdio entry gives way to an HTTP one;
/// otherwise it is left, the skip is said on `out`, and the result is `Ok(false)`. A file that is not a JSON object,
/// or whose `mcpServers` is not one, is an error and is not written; so is anything at `path` that cannot be read, a
/// dangling symlink included, which is never written through. The record names the command or the url, and says
/// whether install created the file and whether it added the `mcpServers` key, so uninstall can take out exactly
/// what install put in. `Ok(true)` when the entry was written.
pub fn wire_json_mcp(
    harness: Harness,
    path: &Path,
    wiring: &McpWiring,
    headers: &[(&str, &str)],
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let existed = std::fs::symlink_metadata(path).is_ok();
    let mut config = if existed { read_config(path)? } else { json!({}) };
    let created_servers = config.get("mcpServers").is_none();
    if has_json_ccting_entry(&config) {
        let recorded = recorded_item(manifest, ItemKind::Mcp, path).map(ManifestItem::wiring);
        // Removing from a copy asks whether the entry is the recorded one; the add below replaces it in place.
        if !recorded.is_some_and(|old| remove_json_mcp_entry(&mut config.clone(), &old)) {
            let _ = writeln!(out, "skipped MCP for {}: {} has a ccting entry install did not write", harness.id(), path.display());
            return Ok(false);
        }
    }
    let (command, url) = match wiring {
        McpWiring::Stdio { command } => {
            add_json_mcp_entry(&mut config, command);
            (Some(command.clone()), None)
        }
        McpWiring::Http { url } => {
            add_json_http_entry(&mut config, url, headers);
            (None, Some(url.clone()))
        }
    };
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    let text = serde_json::to_string_pretty(&config).unwrap_or_default() + "\n";
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let over = url.as_ref().map(|url| format!(" over HTTP ({url})")).unwrap_or_default();
    let item = ManifestItem {
        harness: Some(harness),
        command,
        url,
        created_file: !existed,
        created_servers,
        ..ManifestItem::new(ItemKind::Mcp, path)
    };
    record_item(manifest, item)?;
    let _ = writeln!(out, "wired {NAME} into {}{over}", path.display());
    Ok(true)
}

fn read_config(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let config: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let servers_ok = config.get("mcpServers").is_none_or(Value::is_object);
    if !config.is_object() || !servers_ok {
        return Err(format!("{} is not a JSON object with an mcpServers object; left it as it is", path.display()));
    }
    Ok(config)
}
