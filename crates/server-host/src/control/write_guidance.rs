use serde_json::Value;

pub(super) fn write_guidance(reply: &Value) -> Option<String> {
    reply["lineageGuidance"].as_str().map(str::to_string)
}
