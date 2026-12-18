use super::building_note::building_note;
use super::queued_building_note::queued_building_note;
use serde_json::json;
use std::path::Path;

pub fn building_json(root: &Path, queue_place: Option<u32>) -> String {
    let root_text = root.display().to_string();
    match queue_place {
        Some(place) => json!({
            "indexBuild": "queued",
            "root": root_text,
            "queuePlace": place,
            "message": queued_building_note(root, place),
        }),
        None => json!({"indexBuild": "building", "root": root_text, "message": building_note(root)}),
    }
    .to_string()
}
