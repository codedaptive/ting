// codechi:test zut
use super::ASCII_GLYPHS;

#[test]
fn every_ascii_glyph_is_seven_bit() {
    let g = ASCII_GLYPHS;
    let mut glyphs = vec![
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
    glyphs.extend(g.spinner);
    for glyph in glyphs {
        assert!(glyph.is_ascii(), "{glyph}");
    }
    assert_eq!(
        (g.ok, g.err, g.rail, g.phase_done, g.dash),
        ("[OK]", "[ERR]", "|", "*", "-")
    );
}
