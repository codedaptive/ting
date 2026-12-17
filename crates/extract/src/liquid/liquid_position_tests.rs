// codechi:test rit
use ::source_files::js::line_starts;
use super::liquid_position;

#[test]
fn lines_count_newlines_and_columns_count_from_the_line_start() {
    let starts = line_starts(b"ab\r\ncd\n\nx");
    assert_eq!(liquid_position(&starts, 0), (1, 0));
    assert_eq!(liquid_position(&starts, 2), (1, 2));
    assert_eq!(liquid_position(&starts, 3), (1, 3));
    assert_eq!(liquid_position(&starts, 4), (2, 0));
    assert_eq!(liquid_position(&starts, 8), (4, 0));
    assert_eq!(liquid_position(&starts, 9), (4, 1));
}
