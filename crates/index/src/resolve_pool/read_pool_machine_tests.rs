// codechi:test rit
//! Integration test for the machine reader's database size and parallelism.

mod integration {
    use ::repo_state::git::temp_dir;

    use super::super::read_pool_machine::read_pool_machine;

    #[test]
    fn zit_reads_database_size_and_reports_available_parallelism() {
        let dir = temp_dir("read-pool-machine");
        let db = dir.join("index.db");
        std::fs::write(&db, b"database bytes").unwrap();

        let machine = read_pool_machine(&db);
        assert_eq!(machine.db_size_bytes, 14);
        assert!(machine.available_parallelism >= 1);

        let missing = read_pool_machine(&dir.join("missing.db"));
        assert_eq!(missing.db_size_bytes, 0);
        assert!(missing.available_parallelism >= 1);
    }
}
