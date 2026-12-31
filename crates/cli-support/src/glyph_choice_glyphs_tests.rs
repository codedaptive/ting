// codechi:test zit
use super::{GlyphChoice, ANSI_COLORS, ASCII_CLACK, ASCII_GLYPHS, PLAIN_COLORS, UNICODE_CLACK, UNICODE_GLYPHS};

#[test]
fn zut_glyphs_round_trips_every_choice_through_its_wire_form() {
    for bits in 0..8u8 {
        let choice = GlyphChoice { unicode: bits & 1 != 0, colors: bits & 2 != 0, clack_unicode: bits & 4 != 0 };
        let glyphs = choice.glyphs();
        let keys = if choice.unicode { UNICODE_GLYPHS.ok } else { ASCII_GLYPHS.ok };
        let colors = if choice.colors { ANSI_COLORS } else { PLAIN_COLORS };
        let clack = if choice.clack_unicode { UNICODE_CLACK } else { ASCII_CLACK };
        assert_eq!((glyphs.ok, glyphs.colors, glyphs.clack), (keys, colors, clack), "{choice:?}");
        let wire = serde_json::to_value(GlyphChoice::of(&glyphs)).unwrap();
        assert_eq!(serde_json::from_value::<GlyphChoice>(wire).unwrap().glyphs(), glyphs, "{choice:?}");
    }
}
