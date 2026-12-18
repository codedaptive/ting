use ::server_core::protocol::building_exit_code::BUILDING_EXIT_CODE;
use ::server_core::protocol::building_json::building_json;
use ::server_core::protocol::building_note::building_note;
use std::io::Write;
use std::path::Path;

pub fn write_building_answer(root: &Path, json: bool, out: &mut dyn Write) -> std::io::Result<i32> {
    if json {
        writeln!(out, "{}", building_json(root))?;
        return Ok(BUILDING_EXIT_CODE);
    }
    writeln!(out, "{}", building_note(root))?;
    Ok(0)
}
