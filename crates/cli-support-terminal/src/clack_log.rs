//! clack's log lines.

use super::clack_level::ClackLevel;
use super::glyphs::Glyphs;
use std::io::{self, Write};

/// Writes clack's `log.<level>(message)` (`@clack/prompts` 1.3.0): a gray rail line, the level's coloured symbol
/// before the message's first line, and the gray rail before each further line.
pub fn clack_log(level: ClackLevel, message: &str, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let (c, s) = (&g.colors, &g.clack);
    let (code, sym) = match level {
        ClackLevel::Success => (c.green, s.success),
        ClackLevel::Info => (c.blue, s.info),
        ClackLevel::Warn => (c.yellow, s.warn),
        ClackLevel::Error => (c.red, s.error),
        ClackLevel::Message => (c.gray, s.bar),
    };
    let rail = c.paint(c.gray, s.bar);
    writeln!(out, "{rail}")?;
    let mut lines = message.split('\n');
    writeln!(out, "{}  {}", c.paint(code, sym), lines.next().unwrap_or_default())?;
    for line in lines {
        writeln!(out, "{rail}  {line}")?;
    }
    Ok(())
}
