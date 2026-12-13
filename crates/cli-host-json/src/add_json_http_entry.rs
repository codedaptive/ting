//! `add_json_http_entry`: set the HTTP form of our entry in a JSON config.

use super::name::NAME;
use super::servers::SERVERS;
use serde_json::{json, Map, Value};

/// Sets `mcpServers.<NAME>` to `{"type": "http", "url": url, "headers": {...}}`, the headers in the order given,
/// adding `mcpServers` at the end when missing. The caller checks that `config` is an object whose `mcpServers`,
/// when present, is an object.
pub fn add_json_http_entry(config: &mut Value, url: &str, headers: &[(&str, &str)]) {
    let Some(object) = config.as_object_mut() else { return };
    let servers = object.entry(SERVERS).or_insert_with(|| json!({}));
    if let Some(servers) = servers.as_object_mut() {
        let headers: Map<String, Value> = headers.iter().map(|(name, value)| ((*name).to_owned(), json!(value))).collect();
        servers.insert(NAME.to_owned(), json!({"type": "http", "url": url, "headers": headers}));
    }
}
