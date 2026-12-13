//! `parse_module_config_snapshot`: a stored module-config snapshot read back as its entries.

use super::module_config_entries::ModuleConfigEntries;

/// The entries of a stored snapshot (fork 4fdda779 src/resolution/index.ts:266-276): empty for none, for text that is
/// not JSON, and for JSON that is not an object; of an object, the entries whose value is a string.
pub fn parse_module_config_snapshot(stored: Option<&str>) -> ModuleConfigEntries {
    let parsed = stored.and_then(|text| serde_json::from_str(text).ok());
    let Some(serde_json::Value::Object(entries)) = parsed else {
        return ModuleConfigEntries::new();
    };
    entries
        .into_iter()
        .filter_map(|(path, entry)| match entry {
            serde_json::Value::String(entry) => Some((path, entry)),
            _ => None,
        })
        .collect()
}
