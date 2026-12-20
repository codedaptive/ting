// codechi:test zut

use crate::database::base::is_file_stat_column::is_file_stat_column;

#[test]
fn is_file_stat_column_by_column() {
    let cases = [
        ("size", true),
        ("modified_at", true),
        ("indexed_at", true),
        ("path", false),
        ("content_hash", false),
        ("language", false),
        ("node_count", false),
        ("errors", false),
        ("generated", false),
    ];
    for (column, expected) in cases {
        assert_eq!(is_file_stat_column(column), expected, "{column}");
    }
}
