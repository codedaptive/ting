// codechi:test zut
//! The end of a `/* */` comment.

use super::skip_block::skip_block;

#[test]
fn after_the_closing_marker_or_the_end() {
    assert_eq!(skip_block(b"/* a */ x", 0), 7);
    assert_eq!(skip_block(b"/* open", 0), 7);
    assert_eq!(
        skip_block(b"/*/ x", 0),
        5,
        "the slash of the opener is not a closer"
    );
    assert_eq!(skip_block(b"/**/x", 0), 4);
}
