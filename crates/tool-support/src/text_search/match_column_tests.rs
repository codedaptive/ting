// codechi:test zut
use super::match_column::match_column;

#[test]
fn zut_match_column_counts_utf16_units_of_the_lossy_line() {
    // (label, line, match byte start, column)
    let rows: [(&str, &[u8], usize, usize); 2] = [
        ("utf8", "é😀x".as_bytes(), 6, 3),
        ("invalid bytes", b"x\xff\xfe needle\n", 4, 4),
    ];
    for (label, line, start, column) in rows {
        assert_eq!(match_column(line, start), column, "{label}");
    }
}
