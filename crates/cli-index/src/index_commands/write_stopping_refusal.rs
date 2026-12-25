use ::cli_support::Glyphs;
use ::server_host::builder::BUILDER_STOPPING;
use std::io::{self, Write};

pub(super) fn write_stopping_refusal(message: &str, g: &Glyphs, err: &mut dyn Write) -> io::Result<bool> {
    if message != BUILDER_STOPPING {
        return Ok(false);
    }
    let c = &g.colors;
    writeln!(err, "{} The index builder is stopping; nothing was removed. Run uninit again.", c.paint(c.red, g.err))?;
    Ok(true)
}
