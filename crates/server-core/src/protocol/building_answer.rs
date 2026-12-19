use super::building_exit_code::BUILDING_EXIT_CODE;
use super::building_note::building_note;
use super::{queued_building_note, QueuedPlace};
use serde_json::json;
use std::path::Path;

pub fn building_answer(root: &Path, queue_place: Option<QueuedPlace>, json: bool) -> (String, i32) {
    let note = queue_place.as_ref().map_or_else(|| building_note(root), |place| queued_building_note(root, place));
    if !json {
        return (note, 0);
    }
    (building_json(root, queue_place, note), BUILDING_EXIT_CODE)
}

fn building_json(root: &Path, queue_place: Option<QueuedPlace>, message: String) -> String {
    let root_text = root.display().to_string();
    match queue_place {
        Some(place) => json!({"indexBuild": "queued", "root": root_text, "queuePlace": place.jobs_ahead, "message": message}),
        None => json!({"indexBuild": "building", "root": root_text, "message": message}),
    }
    .to_string()
}
