//! clack's boxed note.

use super::glyphs::Glyphs;
use std::io::{self, Write};

/// Writes clack's `note(body, title)` (`@clack/prompts` 1.3.0): the title on the box's top edge, each body line
/// dimmed and padded inside the box between two blank rows, and the bottom edge joined to the rail. Widths count
/// chars, one column each.
pub fn clack_note(title: &str, body: &str, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let (c, s) = (&g.colors, &g.clack);
    let width = |text: &str| text.chars().count();
    let title_w = width(title);
    // Two columns of padding past the widest of the title and the body lines; so `len - title_w - 1` is at least 1.
    let len = body.split('\n').map(width).max().unwrap_or(0).max(title_w) + 2;
    let rail = c.paint(c.gray, s.bar);
    let blank = format!("{rail}{}{rail}", " ".repeat(len + 2));
    writeln!(out, "{rail}")?;
    let top = s.bar_h.repeat(len - title_w - 1) + s.corner_top_right;
    writeln!(out, "{}  {title} {}", c.paint(c.green, s.step_submit), c.paint(c.gray, &top))?;
    writeln!(out, "{blank}")?;
    for line in body.split('\n') {
        let pad = " ".repeat(len - width(line));
        writeln!(out, "{rail}  {}{pad}{rail}", c.paint(c.dim, line))?;
    }
    writeln!(out, "{blank}")?;
    let bottom = format!("{}{}{}", s.connect_left, s.bar_h.repeat(len + 2), s.corner_bottom_right);
    writeln!(out, "{}", c.paint(c.gray, &bottom))
}
