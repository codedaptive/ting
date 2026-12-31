use super::RegisteredProject;
use serde_json::Value;

pub fn parse_record(text: &str, canonical_root: &str) -> Option<RegisteredProject> {
    let value: Value = serde_json::from_str(text).ok()?;
    if !value.as_object()?.contains_key("commonDir") {
        return None;
    }
    let rec: RegisteredProject = serde_json::from_value(value).ok()?;
    (rec.root == canonical_root).then_some(rec)
}
