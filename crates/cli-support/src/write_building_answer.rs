use ::server_core::protocol::building_answer::building_answer;
use std::io::Write;
use std::path::Path;

pub fn write_building_answer(
    root: &Path,
    queue_place: Option<u32>,
    json: bool,
    out: &mut dyn Write,
) -> std::io::Result<i32> {
    let (line, exit_code) = building_answer(root, queue_place, json);
    writeln!(out, "{line}")?;
    Ok(exit_code)
}
