use super::index_facts_header::index_facts_header;
use cli_support::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
use std::path::Path;

#[test]
fn zut_index_facts_header_store_format() {
    let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
    let mut out = Vec::new();
    index_facts_header(Path::new("/repo"), None, Some(12), &glyphs, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap().lines().last(), Some("Format:  12 (this binary 15)"));
}
