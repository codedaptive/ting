// codechi:test zut
use super::{literal::Literal, mask_code::mask_code};

#[test]
fn distinct_open_and_close() {
    for (text, expected) in [("<x>>y", "< >>y"), ("<x>y", "<   ")] {
        let masked = mask_code(text, b'/', false, |i| {
            (text.as_bytes()[i] == b'<').then(|| Literal {
                close: b">>"[..].into(),
                width: 1,
                multiline: false,
                escape: b""[..].into(),
                interpolation: None,
            })
        });
        assert_eq!(masked, expected, "{text:?}");
    }
}
