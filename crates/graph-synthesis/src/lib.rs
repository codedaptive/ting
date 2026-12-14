//! Identify generated edges during graph replacement and staging.

use serde_json::{Map, Value};

/// A top-level non-null synthesis marker counts even when its value is false or zero.
pub fn is_synthesized(metadata: Option<&Map<String, Value>>) -> bool {
    metadata.and_then(|map| map.get("synthesizedBy")).is_some_and(|by| !by.is_null())
}
