use super::building_note::building_note;
use serde_json::json;
use std::path::Path;

pub fn building_json(root: &Path) -> String {
    json!({"indexBuild": "building", "root": root.display().to_string(), "message": building_note(root)}).to_string()
}
