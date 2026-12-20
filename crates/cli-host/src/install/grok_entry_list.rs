use super::grok_entry::GrokEntry;
use super::{install_system::InstallSystem, json_mcp_entry::NAME, manifest_item::ManifestItem};
use serde_json::Value;

impl GrokEntry {
    pub(super) fn list(system: &dyn InstallSystem, grok: &str, recorded: Option<&ManifestItem>) -> Result<Self, String> {
        let stdout = system.run(grok, &["mcp", "list", "--json"])
            .map_err(|why| format!("cannot list Grok Build's MCP servers: {why}"))?;
        let entries: Vec<Value> = serde_json::from_str(&stdout)
            .map_err(|why| format!("cannot read grok mcp list --json output: {why}"))?;
        let Some(mut entry) = entries.into_iter().find(|entry| entry["name"] == NAME) else {
            return Ok(Self::Gone);
        };
        let Some(item) = recorded else { return Ok(Self::Foreign) };
        entry["name"].take();
        let mut comparable = false;
        if matches_record(&entry, item, &mut comparable) {
            return Ok(Self::Ours);
        }
        Ok(if comparable { Self::Foreign } else { Self::Unknown })
    }
}

fn matches_record(value: &Value, item: &ManifestItem, comparable: &mut bool) -> bool {
    match value {
        Value::String(text) if !text.is_empty() => {
            *comparable = item.command.is_some() || item.url.is_some();
            item.command.as_ref() == Some(text) || item.url.as_ref() == Some(text)
        }
        Value::Array(values) => values.iter().any(|v| matches_record(v, item, comparable)),
        Value::Object(fields) => fields.values().any(|v| matches_record(v, item, comparable)),
        _ => false,
    }
}
