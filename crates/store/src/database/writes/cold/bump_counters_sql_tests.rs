// codechi:test zit
mod integration {
    use rusqlite::{Connection, OptionalExtension};

    use super::super::bump_counters_sql::bump_counters_sql;

    #[test]
    fn validates_all_counters_before_conditionally_advancing_them() {
        for (when, stored, fails, expected, quoted) in [
            ("1", "41", false, "42", "4"),
            ("0", "41", false, "41", "3"),
            ("1", "x", true, "x", "3"),
            ("0", "x", true, "x", "3"),
            ("1", "-3", true, "-3", "3"),
            ("0", "-3", true, "-3", "3"),
        ] {
            let db = Connection::open_in_memory().unwrap();
            db.execute_batch(
                "CREATE TABLE project_metadata (key TEXT PRIMARY KEY, value TEXT, updated_at INTEGER); \
                 INSERT INTO project_metadata VALUES ('kept', 'x', 1), ('it''s', '3', 1);",
            )
            .unwrap();
            db.execute("INSERT INTO project_metadata VALUES ('stored', ?1, 1)", [stored])
                .unwrap();
            let result = db.execute_batch(&bump_counters_sql(&["absent", "it's", "stored"], when));
            if fails {
                assert_eq!(
                    result.unwrap_err().to_string(),
                    "CHECK constraint failed: decimal_counter",
                    "{when} {stored}"
                );
            } else {
                result.unwrap();
            }
            let read = |key: &str| -> Option<(String, i64)> {
                db.query_row(
                    "SELECT value, updated_at FROM project_metadata WHERE key = ?1",
                    [key],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .unwrap()
            };
            let stamp = if expected == "42" {
                let (start, stamp) = read("absent").unwrap();
                let start: i64 = start.parse().unwrap();
                assert!(start > 1_790_000_000_000_000);
                assert_eq!(stamp, start / 1_000);
                stamp
            } else {
                assert_eq!(read("absent"), None, "{when} {stored}");
                1
            };
            for (key, value, time) in [("stored", expected, stamp), ("it's", quoted, stamp), ("kept", "x", 1)] {
                assert_eq!(read(key), Some((value.to_string(), time)), "{when} {stored} {key}");
            }
        }
    }
}
