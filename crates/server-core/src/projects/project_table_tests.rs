// codechi:test rit
use super::ProjectTable;

#[test]
fn a_new_table_is_empty_and_open() {
    let table = ProjectTable::default();
    assert!(table.rows.is_empty());
    assert!(!table.closed);
}
