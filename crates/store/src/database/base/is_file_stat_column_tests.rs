// codechi:test zut
//! `is_file_stat_column`: only `size` and `modified_at` are stat columns.

use crate::database::base::is_file_stat_column::is_file_stat_column;

#[test]
fn size_and_modified_at_are_stat_columns() {
    assert!(is_file_stat_column("size"));
    assert!(is_file_stat_column("modified_at"));
}

#[test]
fn every_other_files_column_is_not() {
    for column in ["path", "content_hash", "language", "indexed_at", "node_count", "errors", "generated"] {
        assert!(!is_file_stat_column(column), "{column}");
    }
}
