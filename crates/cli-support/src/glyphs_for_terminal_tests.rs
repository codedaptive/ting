// codechi:test zit
use super::{glyphs_for_terminal, Glyphs, ANSI_COLORS, ASCII_GLYPHS, PLAIN_COLORS, UNICODE_GLYPHS};

#[test]
fn chosen_glyphs_match_one_of_the_plain_sets() {
    // `clack` is chosen apart from the glyph keys (CCTING_ASCII/UNICODE do not move it), so it is not compared.
    let mut chosen = *glyphs_for_terminal();
    chosen.colors = PLAIN_COLORS;
    let unicode = Glyphs { clack: chosen.clack, ..UNICODE_GLYPHS };
    let ascii = Glyphs { clack: chosen.clack, ..ASCII_GLYPHS };
    assert!(chosen == unicode || chosen == ascii);
}

#[test]
fn chosen_colors_match_one_of_the_palettes() {
    let colors = glyphs_for_terminal().colors;
    assert!(colors == ANSI_COLORS || colors == PLAIN_COLORS);
}

#[test]
fn chosen_glyphs_have_the_same_pointer_on_every_call() {
    let first = glyphs_for_terminal();
    for _ in 0..10 {
        assert!(std::ptr::eq(first, glyphs_for_terminal()));
    }
}
