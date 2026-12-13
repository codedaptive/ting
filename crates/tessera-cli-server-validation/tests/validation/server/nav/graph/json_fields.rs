use super::*;

/// Check and remove the state fields added by rule 53, and callers' and impact's completeness.
/// For impact also check and remove each affected entry's rule 49 uncertainty mark.
pub(super) fn fork_json(command: &str, mut value: Value) -> Value {
    let object = value.as_object_mut().unwrap_or_else(|| panic!("{command}: not an object"));
    if let Some(stale) = take_last(object, "staleFiles") {
        assert!(!array(&stale).is_empty() && array(&stale).iter().all(Value::is_string), "{command}: staleFiles {stale}");
    }
    let state = take_last(object, "indexState").unwrap_or_else(|| panic!("{command}: indexState is not last"));
    assert!(!array(&state).is_empty(), "{command}: indexState {state}");
    for layer in array(&state) {
        let keys: Vec<&str> = layer.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
        assert_eq!(keys, ["folder", "revision", "writes"], "{command}: {layer}");
        assert!(layer["folder"].is_string() && (layer["revision"].is_string() || layer["revision"].is_null()), "{layer}");
        assert!(layer["writes"].is_u64(), "{command}: {layer}");
    }
    if command != "callees" {
        let completeness = take_last(object, "completeness")
            .unwrap_or_else(|| panic!("{command}: completeness is not last"));
        let keys: Vec<&str> = completeness.as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        assert_eq!(keys, ["complete", "reasons"], "{command}: {completeness}");
        let reasons = array(&completeness["reasons"]);
        assert_eq!(
            completeness["complete"], json!(reasons.is_empty()), "{command}: {completeness}"
        );
        assert!(reasons.iter().all(|r| r["kind"].is_string() && r["detail"].is_string()));
    } else {
        assert!(!object.contains_key("completeness"), "{command}: {object:?}");
    }
    if command == "impact" {
        for definition in object.get_mut("definitions").and_then(Value::as_array_mut).into_iter().flatten() {
            strip_uncertain_paths(definition.get_mut("affected"));
        }
        strip_uncertain_paths(object.get_mut("affected"));
    }
    value
}

/// Checks that every entry of an impact `affected` list ends with a bool `uncertainPath` (rule 49), and removes it.
fn strip_uncertain_paths(affected: Option<&mut Value>) {
    for entry in affected.and_then(Value::as_array_mut).into_iter().flatten() {
        let mark = entry.as_object_mut().and_then(|o| take_last(o, "uncertainPath"));
        assert!(mark.as_ref().is_some_and(Value::is_boolean), "impact: uncertainPath is not last: {entry}");
    }
}

/// `key`'s value removed from `object` when it is the last key; `None` when `object` lacks it. A `key` that is there
/// but not last fails the test.
fn take_last(object: &mut serde_json::Map<String, Value>, key: &str) -> Option<Value> {
    if object.keys().next_back().map(String::as_str) == Some(key) {
        return object.remove(key);
    }
    assert!(!object.contains_key(key), "{key} is not the last key");
    None
}
