// codechi:test zit
//! Tests for `is_path_segment`.

use super::{is_path_segment, lex_rust_tokens};

#[test]
fn names_and_path_keywords_are_segments_other_tokens_are_not() {
    let source = "a self Self super crate r#type fn let :: 1 'a";
    let segments: Vec<bool> = lex_rust_tokens(source)
        .iter()
        .map(|token| is_path_segment(source, token))
        .collect();
    assert_eq!(
        segments,
        [true, true, true, true, true, true, false, false, false, false, false]
    );
}
