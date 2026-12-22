// codechi:test zut
use rusqlite::Connection;

use super::bump_counters_sql::bump_counters_sql;

#[test]
fn starts_absent_counters_from_the_clock_and_moves_stored_ones_by_one() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE project_metadata (key TEXT PRIMARY KEY, value TEXT, updated_at INTEGER); \
         INSERT INTO project_metadata VALUES ('kept', '7', 1), ('stored', '41', 1), ('bad', 'x', 1), ('it''s', '3', 1);",
    )
    .unwrap();
    db.execute_batch(&bump_counters_sql(&["absent", "stored", "bad", "it's"])).unwrap();
    let read = |key: &str| -> (String, i64) {
        db.query_row("SELECT value, updated_at FROM project_metadata WHERE key = ?1", [key], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
    };
    let (absent, stamped) = read("absent");
    let absent: u64 = absent.parse().unwrap();
    assert!(absent > 1_790_000_000_000_000, "{absent}");
    assert_eq!(stamped, i64::try_from(absent / 1_000).unwrap());
    for (key, value, updated_at) in [("stored", "42", stamped), ("it's", "4", stamped), ("kept", "7", 1), ("bad", "x", 1)] {
        assert_eq!(read(key), (value.to_string(), updated_at), "{key}");
    }
}
