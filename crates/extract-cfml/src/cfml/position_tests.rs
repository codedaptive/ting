// codechi:test zit
//! Lines are one-based; columns count UTF-16 units, not bytes.

use super::CfmlExtractor;
use ::shared::Language;
use ::tree_sitter::Point;

#[test]
fn zut_position_is_one_based_with_utf16_columns() {
    let source = "ab\n\u{e9}\u{1F600}x";
    let extractor = CfmlExtractor::new("a.cfm", source, Language::Cfml, 0);
    assert_eq!(extractor.position(Point { row: 0, column: 1 }, 1), (1, 1));
    // `é` is 2 bytes and 1 unit, the emoji 4 bytes and 2 units: `x` is at byte 9, unit 3.
    assert_eq!(extractor.position(Point { row: 1, column: 6 }, 9), (2, 3));
}
