//! clack's intro line.

use super::glyphs::Glyphs;
use std::io::{self, Write};

/// Writes clack's `intro(title)` (`@clack/prompts` 1.3.0): the gray frame start, two spaces, the title.
pub fn clack_intro(title: &str, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "{}  {title}", g.colors.paint(g.colors.gray, g.clack.bar_start))
}
