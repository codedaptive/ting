use ::server_core::protocol::building_exit_code::BUILDING_EXIT_CODE;
use ::server_core::protocol::building_json::building_json;
use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::queued_building_note;
use std::io::Write;
use std::path::Path;

pub fn write_building_answer(
    root: &Path,
    queue_place: Option<u32>,
    json: bool,
    out: &mut dyn Write,
) -> std::io::Result<i32> {
    if json {
        writeln!(out, "{}", building_json(root, queue_place))?;
        return Ok(BUILDING_EXIT_CODE);
    }
    let note = queue_place.map_or_else(|| building_note(root), |place| queued_building_note(root, place));
    writeln!(out, "{note}")?;
    Ok(0)
}
