// codechi:test zut
//! `update_changes_content`: a `files` update counts only outside the stat columns; index tables always count;
//! metadata never does.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use crate::database::base::update_changes_content::update_changes_content;

fn values(columns: &[&str]) -> BTreeMap<String, TypedValue> {
    columns.iter().map(|column| (column.to_string(), TypedValue::Int(1))).collect()
}

#[test]
fn a_files_update_of_only_stat_columns_is_not_a_change() {
    assert!(!update_changes_content("files", &values(&["size"])));
    assert!(!update_changes_content("files", &values(&["modified_at"])));
    assert!(!update_changes_content("files", &values(&["indexed_at"])));
    assert!(!update_changes_content("files", &values(&["size", "modified_at", "indexed_at"])));
}

#[test]
fn a_files_update_touching_another_column_is_a_change() {
    assert!(update_changes_content("files", &values(&["size", "content_hash"])));
}

#[test]
fn index_tables_count_and_metadata_does_not() {
    for table in ["nodes", "edges", "unresolved_refs"] {
        assert!(update_changes_content(table, &values(&["status"])), "{table}");
    }
    assert!(!update_changes_content("project_metadata", &values(&["value"])));
}
