use super::{
    find_on_path::find_on_path, grok_entry::GrokEntry, install_system::InstallSystem,
    json_mcp_entry::NAME, manifest_item::ManifestItem,
};
use std::io::Write;

pub(super) fn remove_grok_mcp(
    item: &ManifestItem,
    system: &dyn InstallSystem,
    path_var: Option<&str>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let grok = find_on_path(path_var, "grok")
        .ok_or_else(|| "cannot remove the ccting entry from Grok Build: grok is not on PATH".to_owned())?;
    let grok = grok.to_string_lossy();
    match GrokEntry::list(system, &grok, Some(item))? {
        GrokEntry::Gone => {
            let _ = writeln!(out, "skipped the Grok Build MCP entry: it is gone");
        }
        GrokEntry::Unknown => {
            let _ = writeln!(out, "skipped the Grok Build MCP entry: cannot verify ownership");
            return Ok(false);
        }
        GrokEntry::Foreign => {
            let _ = writeln!(out, "skipped the Grok Build MCP entry: changed since install");
            return Ok(false);
        }
        GrokEntry::Ours => {
            let scope = item.scope.as_deref().unwrap_or("user");
            system.run(&grok, &["mcp", "remove", "--scope", scope, NAME])
                .map_err(|why| format!("grok mcp remove failed: {why}"))?;
            let _ = writeln!(out, "removed the ccting entry from Grok Build");
        }
    }
    Ok(true)
}
