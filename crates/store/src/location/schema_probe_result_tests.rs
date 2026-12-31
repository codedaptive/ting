// codechi:test zit
//! The adapter distinguishes a store version, no store version, NOTADB and inability to inspect.

mod integration {
    use super::super::probe_schema::probe_schema;
    use super::super::schema_probe_result::SchemaProbeResult;
    use crate::test_dir::TestDir;
    use rusqlite::Connection;

    /// A SQLite file at `path` made by `sql`, closed before the probe runs.
    fn sqlite_file(path: &std::path::Path, sql: &str) {
        Connection::open(path).unwrap().execute_batch(sql).unwrap();
    }

    #[test]
    fn zit_keeps_the_four_inspection_outcomes_distinct() {
        let root = TestDir::new("schema-probe-results");
        let path = root.join("fixture.db");
        assert_eq!(probe_schema(&path), SchemaProbeResult::Unknown);
        assert!(
            !path.exists(),
            "the probe must not create a missing file"
        );
        std::fs::write(&path, b"hello").unwrap();
        assert_eq!(probe_schema(&path), SchemaProbeResult::NotSqlite);
        std::fs::remove_file(&path).unwrap();
        sqlite_file(&path, "CREATE TABLE fixture(x); DROP TABLE fixture;");
        assert_eq!(probe_schema(&path), SchemaProbeResult::NoSchema);
        let view = root.join("view.db");
        sqlite_file(&view, "CREATE VIEW nodes AS SELECT 1");
        assert_eq!(
            probe_schema(&view),
            SchemaProbeResult::NoSchema,
            "a view is not a store"
        );
        let store = root.join("store.db");
        drop(crate::Store::open_writer(&store).unwrap());
        assert_eq!(probe_schema(&store), SchemaProbeResult::Schema);
    }

    #[test]
    fn zit_a_bare_nodes_table_without_a_store_version_is_no_schema() {
        let root = TestDir::new("schema-probe-bare-nodes");
        let path = root.join("fixture.db");
        sqlite_file(&path, "CREATE TABLE nodes(x)");
        assert_eq!(probe_schema(&path), SchemaProbeResult::NoSchema);
    }
}
