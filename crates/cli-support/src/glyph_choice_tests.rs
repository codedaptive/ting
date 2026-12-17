// codechi:test zut
use super::GlyphChoice;
use serde_json::json;

#[test]
fn zut_glyph_choice_wire_shape() {
    let choice = GlyphChoice { unicode: true, colors: false, clack_unicode: true };
    let wire = json!({"unicode": true, "colors": false, "clackUnicode": true});
    assert_eq!(serde_json::to_value(choice).unwrap(), wire);
    assert_eq!(serde_json::from_value::<GlyphChoice>(wire).unwrap(), choice);
}
