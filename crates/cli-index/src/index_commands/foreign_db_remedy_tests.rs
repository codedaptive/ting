// codechi:test rit
mod integration {
    use super::super::foreign_db_remedy;
    use ::shared::test_support::TempDir;
    use ::shared::PROGRAM_NAME;

    #[test]
    fn zit_foreign_db_remedy_picks_the_line_by_db_key_then_key_refusal() {
        let with_key = TempDir::new("cli-index-foreign-db-remedy-key");
        std::fs::write(with_key.join("db.key"), b"").unwrap();
        let without_key = TempDir::new("cli-index-foreign-db-remedy-no-key");
        let rows = [
            ("db.key present, key accepted", &with_key, false, format!(
                "It may be an encrypted index: restore the db.key it was made with in {} before moving or deleting that file, then run \"{PROGRAM_NAME} init\" again.",
                with_key.path.display())),
            ("db.key present, key refused", &with_key, true, format!(
                "It may be an encrypted index: restore the db.key it was made with in {} before moving or deleting that file, then run \"{PROGRAM_NAME} init\" again.",
                with_key.path.display())),
            ("db.key absent, key refused", &without_key, true, format!(
                "If this is an encrypted index, restore its db.key in {}; otherwise move that file aside. Then run \"{PROGRAM_NAME} init\" again.",
                without_key.path.display())),
            ("db.key absent, key accepted", &without_key, false, format!("Move or delete that file, then run \"{PROGRAM_NAME} init\" again.")),
        ];
        for (row, dir, key_refused, expected) in rows {
            assert_eq!(foreign_db_remedy(&dir.path, key_refused), expected, "{row}");
        }
    }
}
