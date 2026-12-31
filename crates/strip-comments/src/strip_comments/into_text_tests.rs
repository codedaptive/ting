// codechi:test zut
//! Bytes back to text.

use super::into_text::into_text;

#[test]
fn valid_text_is_exact_and_invalid_text_is_replaced_not_lost() {
    assert_eq!(into_text("é🚀".as_bytes().to_vec()), "é🚀");
    assert_eq!(into_text(vec![b'a', 0xff, b'b']), "a\u{fffd}b");
}
