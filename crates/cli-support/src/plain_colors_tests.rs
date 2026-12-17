// codechi:test zit
use super::{Colors, PLAIN_COLORS};

#[test]
fn plain_palette_has_no_escape_sequences() {
    assert_eq!(
        PLAIN_COLORS,
        Colors {
            reset: "",
            bold: "",
            dim: "",
            red: "",
            green: "",
            yellow: "",
            blue: "",
            cyan: "",
            white: "",
            gray: "",
        }
    );
}
