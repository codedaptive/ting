use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;

pub(crate) fn warn_rebuild_in_progress(
    rebuild_in_progress: bool,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Result<(), String> {
    if !rebuild_in_progress {
        return Ok(());
    }
    let c = &glyphs.colors;
    writeln!(err, "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.", c.paint(c.yellow, glyphs.warn))
        .map_err(|error| error.to_string())
}
