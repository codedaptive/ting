// codechi:test zit
use super::test_glyph::test_glyph;
use crate::blast::AreaTests;

#[test]
fn each_signal_has_its_glyph() {
    let glyphs: Vec<&str> = [
        AreaTests::Changed,
        AreaTests::Stale,
        AreaTests::Untested,
        AreaTests::Na,
    ]
    .into_iter()
    .map(test_glyph)
    .collect();
    assert_eq!(glyphs, ["✓", "⚠", "✗", "–"]);
}
