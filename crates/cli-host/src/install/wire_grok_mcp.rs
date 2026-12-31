use super::{
    find_on_path::find_on_path, grok_entry::GrokEntry, harness::Harness, install_env::InstallEnv,
    install_location::InstallLocation, install_manifest::InstallManifest, item_kind::ItemKind,
    json_mcp_entry::NAME, manifest_item::ManifestItem, record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

pub(super) fn wire_grok_mcp(
    env: &InstallEnv,
    ours: &Path,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let Some(grok) = find_on_path(env.path.as_deref(), "grok") else {
        let _ = writeln!(out, "skipped MCP for grok: grok is not on PATH");
        return Ok(false);
    };
    let grok = grok.to_string_lossy();
    let path = Harness::Grok.mcp_path(&env.home, &env.cwd, InstallLocation::Global);
    let recorded = recorded_item(manifest, ItemKind::Mcp, &path);
    let command = ours.display().to_string();
    let item = match (GrokEntry::list(env.system.as_ref(), &grok, recorded)?, recorded) {
        (GrokEntry::Ours, Some(item)) if item.command.as_ref() == Some(&command) => item.clone(),
        (GrokEntry::Gone, _) | (GrokEntry::Ours, Some(_)) => {
            env.system.run(&grok, &["mcp", "add", "--scope", "user", NAME, "--", &command, "serve", "--mcp"])
                .map_err(|why| format!("grok mcp add failed: {why}"))?;
            ManifestItem {
                harness: Some(Harness::Grok),
                command: Some(command),
                scope: Some("user".into()),
                ..ManifestItem::new(ItemKind::Mcp, &path)
            }
        }
        (GrokEntry::Foreign, _) => {
            let _ = writeln!(out, "skipped MCP for grok: Grok Build has a ccting entry install did not write");
            return Ok(false);
        }
        _ => {
            let _ = writeln!(out, "skipped MCP for grok: cannot verify ownership of the ccting entry");
            return Ok(false);
        }
    };
    record_item(manifest, item)?;
    let _ = writeln!(out, "wired ccting into Grok Build (user scope)");
    Ok(true)
}
