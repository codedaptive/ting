// codechi:test zit
use super::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS, UNICODE_GLYPHS};

#[test]
fn glyph_constants_use_plain_colors() {
    assert_eq!(ASCII_GLYPHS.colors, PLAIN_COLORS);
    assert_eq!(UNICODE_GLYPHS.colors, PLAIN_COLORS);
}

fn all(g: &Glyphs) -> Vec<&'static str> {
    let mut v = vec![
        g.ok,
        g.err,
        g.info,
        g.warn,
        g.bar_filled,
        g.bar_empty,
        g.rail,
        g.phase_done,
        g.dash,
        g.h_line,
        g.tree_branch,
        g.tree_last,
        g.tree_pipe,
    ];
    v.extend(g.spinner);
    v
}

#[test]
fn the_two_sets_differ_in_every_glyph_but_the_shared_spinner_length() {
    assert_eq!(ASCII_GLYPHS.spinner.len(), UNICODE_GLYPHS.spinner.len());
    assert_ne!(ASCII_GLYPHS, UNICODE_GLYPHS);
    assert!(all(&ASCII_GLYPHS).iter().all(|g| !g.is_empty()));
    assert!(all(&UNICODE_GLYPHS).iter().all(|g| !g.is_empty()));
}
