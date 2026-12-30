use std::collections::BTreeSet;

use serde_json::Value;

pub fn unread_in_time(names: [Option<&Value>; 2]) -> BTreeSet<String> {
    names
        .into_iter()
        .flatten()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
