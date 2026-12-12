use super::grok_entry::GrokEntry;
use super::{install_system::InstallSystem, json_mcp_entry::NAME, manifest_item::ManifestItem};
use serde_json::Value;

impl GrokEntry {
    pub(super) fn list(system: &dyn InstallSystem, grok: &str, recorded: Option<&ManifestItem>) -> Result<Self, String> {
        let stdout = system.run(grok, &["mcp", "list", "--json"])
            .map_err(|why| format!("cannot list Grok Build's MCP servers: {why}"))?;
        let entries: Vec<Value> = serde_json::from_str(&stdout)
            .map_err(|why| format!("cannot read grok mcp list --json output: {why}"))?;
        let Some(entry) = entries.iter().find(|entry| entry["name"] == NAME) else {
            return Ok(Self::Gone);
        };
        let Some(item) = recorded else { return Ok(Self::Foreign) };
        if entry["command"].as_str().is_some_and(|command| Some(command) != item.command.as_deref()) {
            return Ok(Self::Foreign);
        }
        Ok(Self::Ours)
    }
}
