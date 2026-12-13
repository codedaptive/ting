//! `has_json_ccting_entry`: whether a JSON config has the `ccting` entry.

use super::name::NAME;
use super::servers::SERVERS;
use serde_json::Value;

/// True when `mcpServers` has a `ccting` entry.
pub fn has_json_ccting_entry(config: &Value) -> bool {
    config.get(SERVERS).and_then(|servers| servers.get(NAME)).is_some()
}
