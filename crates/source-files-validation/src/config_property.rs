//! Property lookup on the strict JSON arena, with JSON.parse's last-definition-wins rule.

use source_files_liquid::json::JsonKind;

pub fn config_property(object: &JsonKind, key: &str) -> Option<usize> {
    let JsonKind::Object(properties) = object else { return None };
    properties.iter().rev().find_map(|(name, value)| {
        name.iter().copied().eq(key.encode_utf16()).then_some(*value)
    })
}
