// codechi:test rit
use rusqlite::Connection;
use store::Store;

use crate::temp_dir::TempDir;

#[test]
fn fresh_store_has_exact_failed_reference_index_layout() {
    let dir = TempDir::new("failed-layout-fresh");
    let writer = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(writer.schema_version().unwrap(), 11);
    let raw = Connection::open(dir.index()).unwrap();
    let indexes: Vec<(String, String)> = raw.prepare("SELECT name, sql FROM sqlite_master WHERE type='index' AND tbl_name='unresolved_refs' AND name NOT LIKE 'sqlite_%' ORDER BY name").unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(indexes.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), [
        "idx_unresolved_failed_module_member", "idx_unresolved_failed_module_name", "idx_unresolved_failed_tail",
        "idx_unresolved_file_path", "idx_unresolved_from_name", "idx_unresolved_name", "idx_unresolved_pending_id",
    ]);
    for (name, sql) in &indexes {
        if name.starts_with("idx_unresolved_failed_") || name == "idx_unresolved_pending_id" {
            assert!(sql.to_uppercase().contains("WHERE"), "{name}: {sql}");
            assert!(sql.contains(if name == "idx_unresolved_pending_id" { "'pending'" } else { "'failed'" }), "{name}: {sql}");
            if name.starts_with("idx_unresolved_failed_module_") { assert!(sql.contains("module_parked"), "{name}: {sql}"); }
        }
    }
}
