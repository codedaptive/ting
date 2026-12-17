//! Grok Build owns the format of its user configuration.

use cli_host_harness::{Harness, InstallEnv};
use cli_host_json::NAME;
use cli_host_manifest::{record_item, InstallManifest, ItemKind, ManifestItem};
use std::io::Write;
use std::path::Path;

pub(super) fn wire_grok(
    env: &InstallEnv,
    ours: &Path,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<(), String> {
    if !env.grok_on_path() {
        let _ = writeln!(out, "skipped MCP for Grok Build: grok is not on PATH");
        return Ok(());
    }
    let list = env.system.run("grok", &["mcp", "list"])?;
    // Grok prints "name: command". Another server may itself run ccting.
    let present = list.lines().any(|line| {
        line.split_once(':').map_or(line, |(name, _)| name).trim() == NAME
    });
    if present && !manifest.items.iter().any(ManifestItem::is_grok_mcp) {
        let _ = writeln!(out, "skipped MCP for Grok Build: install did not write the {NAME} entry");
        return Ok(());
    }
    let command = ours.to_str().ok_or("Grok Build needs a UTF-8 executable path")?;
    env.system.run("grok", &["mcp", "add", NAME, "--", command, "serve", "--mcp"])?;
    record_item(manifest, ManifestItem {
        harness: Some(Harness::Grok),
        command: Some(command.into()),
        ..ManifestItem::new(ItemKind::Mcp, Path::new(""))
    })?;
    let _ = writeln!(out, "wired {NAME} into Grok Build (user scope, serve --mcp)");
    Ok(())
}
