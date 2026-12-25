use ::cli_support::Glyphs;
use std::io::{self, Write};

const BUILDER_STOPPING: &str = "the index builder is stopping";

pub(super) fn write_stopping_refusal(message: &str, g: &Glyphs, err: &mut dyn Write) -> io::Result<bool> {
    if message != BUILDER_STOPPING {
        return Ok(false);
    }
    let c = &g.colors;
    writeln!(err, "{} The index builder is stopping; nothing was removed. Run uninit again.", c.paint(c.red, g.err))?;
    Ok(true)
}
