use serde_json::Value;

pub fn is_ping_id(id: &Value) -> bool {
    id.as_str().is_some_and(|text| text.starts_with("ccting-ping-"))
}
