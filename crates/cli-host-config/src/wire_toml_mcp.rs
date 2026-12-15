//! `wire_toml_mcp`: add the `ccting` MCP entry to Codex's `config.toml`.

use cli_install_data::McpWiring;
use cli_host_manifest::{create_dirs, InstallManifest, ItemKind, ManifestItem, record_item, recorded_item};
use cli_host_harness::Harness;
use cli_host_toml::{add_toml_http_entry, add_toml_mcp_entry, has_toml_ccting_entry, remove_toml_mcp_entry, ENTRY_PATH};
use std::io::Write;
use std::path::Path;

/// Appends the `[mcp_servers.ccting]` block for `wiring` to `path`, leaving every other line as it is: a `Stdio`
/// wiring runs its command with `serve --mcp`, an `Http` one reaches its url with `headers` as `env_http_headers` (a
/// `Stdio` wiring sends none, so they are not written). A `path` that exists as anything, a dangling symlink included, is read first, and a read error
/// is returned, so a link is never written through to a missing target. An entry already there in any form
/// `has_toml_ccting_entry` reads is replaced only when install recorded it and `remove_toml_mcp_entry` finds its
/// table with the recorded command or url line, so a recorded stdio entry gives way to an HTTP one; otherwise the
/// file is left byte for byte, the skip is said on `out`, and the result is `Ok(false)`. `Ok(true)` when the entry
/// was written.
pub fn wire_toml_mcp(
    harness: Harness,
    path: &Path,
    wiring: &McpWiring,
    headers: &[(&str, &str)],
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let existed = std::fs::symlink_metadata(path).is_ok();
    let mut text = if existed {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?
    } else {
        String::new()
    };
    if has_toml_ccting_entry(&text) {
        let recorded = recorded_item(manifest, ItemKind::Mcp, path).map(ManifestItem::wiring);
        match recorded.and_then(|old| remove_toml_mcp_entry(&text, &old)) {
            Some(rest) => text = rest,
            None => {
                let _ = writeln!(out, "skipped MCP for {}: {} has a ccting entry install did not write", harness.id(), path.display());
                return Ok(false);
            }
        }
    }
    let (block, command, url) = match wiring {
        McpWiring::Stdio { command } => (add_toml_mcp_entry(&text, command), Some(command.clone()), None),
        McpWiring::Http { url } => (add_toml_http_entry(&text, url, headers), None, Some(url.clone())),
    };
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    std::fs::write(path, block).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let over = url.as_ref().map(|url| format!(" over HTTP ({url})")).unwrap_or_default();
    let item = ManifestItem {
        harness: Some(harness),
        command,
        url,
        created_file: !existed,
        ..ManifestItem::new(ItemKind::Mcp, path)
    };
    record_item(manifest, item)?;
    let _ = writeln!(out, "wired {} into {}{over}", ENTRY_PATH[1], path.display());
    Ok(true)
}
