// codechi:test zut
//! Tests for `utf16_column`: byte offsets to 0-based UTF-16 columns, on the first line and a later one.

use super::utf16_column::utf16_column;

#[test]
fn utf16_column_counts_utf16_units_from_the_line_start() {
    // Bytes: a=0, é=1..3 (two bytes, one unit), 😀=3..7 (four bytes, two units), b=7, \n=8, x=9, é=10..12.
    let text = "aé😀b\nxé";
    let starts = ::kernel::textutil::line_starts(text);
    let rows = [
        (0, 0),  // line start
        (1, 1),  // after ASCII "a"
        (3, 2),  // after "é": two bytes, one unit
        (7, 4),  // after "😀": four bytes, two units
        (8, 5),  // after "b", at the line break
        (9, 0),  // second line start
        (10, 1), // after "x"
        (12, 2), // end of text, after "é"
    ];
    for (byte, column) in rows {
        assert_eq!(utf16_column(text, &starts, byte), column, "byte {byte}");
    }
}
