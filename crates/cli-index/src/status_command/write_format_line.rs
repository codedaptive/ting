use ::cli_support::Glyphs;
use ::store::schema::STORE_SCHEMA_VERSION;
use std::io::{self, Write};

pub(super) fn write_format_line(store_format: Option<i32>, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let format = match store_format {
        Some(n) if n != STORE_SCHEMA_VERSION => format!("{n} (this binary {STORE_SCHEMA_VERSION})"),
        Some(n) => n.to_string(),
        None => "unknown".into(),
    };
    writeln!(out, "{}  {format}", g.colors.paint(g.colors.cyan, "Format:"))
}
