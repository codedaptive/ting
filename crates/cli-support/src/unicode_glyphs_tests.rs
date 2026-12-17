// codechi:test zut
use super::UNICODE_GLYPHS;

#[test]
fn the_unicode_set_is_the_forks() {
    let g = UNICODE_GLYPHS;
    assert_eq!((g.ok, g.err, g.info, g.warn), ("✓", "✗", "ℹ", "⚠"));
    assert_eq!((g.rail, g.phase_done, g.dash), ("│", "◆", "—"));
    assert_eq!(g.spinner, ["·", "✢", "✳", "✶", "✻", "✽"]);
}
