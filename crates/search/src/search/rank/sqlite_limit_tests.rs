// codechi:test zut
//! `sqlite_limit`: how SQLite reads a JS number bound to `LIMIT ?` (the fork's `node:sqlite` binds it with
//! `sqlite3_bind_double`), checked against SQLite itself through rusqlite.

use rusqlite::{params, Connection};

use super::sqlite_limit::sqlite_limit;

/// Rows in the probe table.
const ROWS: usize = 6;

/// What SQLite gives for `SELECT x FROM t LIMIT ?` with `value` bound as a double: the row count, or the error.
fn sqlite_rows(value: f64) -> Result<usize, String> {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE t(x INTEGER); INSERT INTO t VALUES (1), (2), (3), (4), (5), (6);")
        .unwrap();
    let mut stmt = conn.prepare("SELECT x FROM t LIMIT ?").unwrap();
    let rows = stmt
        .query_map(params![value], |row| row.get::<_, i64>(0))
        .map_err(|err| err.to_string())?;
    rows.collect::<Result<Vec<i64>, _>>()
        .map(|rows| rows.len())
        .map_err(|err| err.to_string())
}

fn mismatch() -> Result<usize, String> {
    Err("datatype mismatch".to_string())
}

fn table() -> Vec<(f64, Result<usize, String>)> {
    vec![
        (0.0, Ok(0)),
        (1.0, Ok(1)),
        (2.0, Ok(2)),
        (5.0, Ok(5)),
        (-1.0, Ok(usize::MAX)),
        (-5.0, Ok(usize::MAX)),
        (9.2e18, Ok(9_200_000_000_000_000_000)),
        (f64::NAN, mismatch()),
        (f64::INFINITY, mismatch()),
        (f64::NEG_INFINITY, mismatch()),
        (2.5, mismatch()),
        (1e19, mismatch()),
        (-9.3e18, mismatch()),
        (2f64.powi(63), mismatch()),
    ]
}

#[test]
fn an_integral_value_in_range_is_the_limit_a_negative_one_none_and_anything_else_a_mismatch() {
    for (value, expected) in table() {
        assert_eq!(sqlite_limit(value), expected, "value {value}");
    }
}

#[test]
fn sqlite_itself_agrees_for_every_value() {
    for (value, _) in table() {
        let ours = sqlite_limit(value);
        let real = sqlite_rows(value);
        match (&ours, &real) {
            (Ok(limit), Ok(rows)) => assert_eq!(*rows, (*limit).min(ROWS), "value {value}"),
            (Err(ours), Err(real)) => {
                assert_eq!(ours, "datatype mismatch", "value {value}");
                assert!(real.contains("datatype mismatch"), "value {value}: {real}");
            }
            _ => panic!("value {value}: ours {ours:?}, SQLite {real:?}"),
        }
    }
}
