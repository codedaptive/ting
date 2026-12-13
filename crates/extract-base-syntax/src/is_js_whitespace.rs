//! JavaScript's whitespace set for string trimming and regex `\s`: includes BOM, excludes NEXT LINE.

pub fn is_js_whitespace(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{0085}')
}
