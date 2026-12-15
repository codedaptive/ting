//! The graph commands' answer for a symbol that names no definition
//! (`codegraph.ts:366-367,2770` at `4fdda779`).

use super::format_symbol_not_found::format_symbol_not_found;
use ::cli_support_terminal::Glyphs;

/// The info glyph painted blue, then `format_symbol_not_found` over `names` (the search's names
/// for `symbol`, `suggested_names`), ending in "\n".
pub fn not_found_line(
    symbol: &str,
    names: &[String],
    glyphs: &Glyphs,
) -> String {
    let c = &glyphs.colors;
    let words = format_symbol_not_found(symbol, names);
    format!("{} {words}\n", c.paint(c.blue, glyphs.info))
}
