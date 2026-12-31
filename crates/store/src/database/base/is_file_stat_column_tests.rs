// codechi:test zut

use crate::database::base::is_file_stat_column::is_file_stat_column;

#[test]
fn size_modified_at_and_indexed_at_are_stat_columns() {
    for column in ["size", "modified_at", "indexed_at"] {
        assert!(is_file_stat_column(column), "{column}");
    }
}

#[test]
fn every_other_files_column_is_not() {
    for column in ["path", "content_hash", "language", "node_count", "errors", "generated"] {
        assert!(!is_file_stat_column(column), "{column}");
    }
}
