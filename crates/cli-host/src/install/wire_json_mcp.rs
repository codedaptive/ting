use super::{
    create_dirs::create_dirs, harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind,
    json_mcp_entry::{add_json_http_entry, add_json_mcp_entry, has_json_ccting_entry, remove_json_mcp_entry, NAME},
    manifest_item::ManifestItem, mcp_wiring::McpWiring, record_item::record_item, recorded_item::recorded_item,
};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

pub(super) fn wire_json_mcp(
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
        let recorded = recorded_item(manifest, ItemKind::Mcp, path).map(McpWiring::of_item);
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
