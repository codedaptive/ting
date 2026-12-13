//! clack's outro line.

use super::glyphs::Glyphs;
use std::io::{self, Write};

/// Writes clack's `outro(message)` (`@clack/prompts` 1.3.0): a gray rail line, the gray frame end, two spaces,
/// the message, and a blank line.
pub fn clack_outro(message: &str, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "{}", c.paint(c.gray, g.clack.bar))?;
    writeln!(out, "{}  {message}\n", c.paint(c.gray, g.clack.bar_end))
}
