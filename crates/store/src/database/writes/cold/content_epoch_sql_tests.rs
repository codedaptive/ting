// codechi:test zut

use rusqlite::Connection;

use super::content_epoch_sql::content_epoch_sql;

#[test]
fn creates_and_preserves_content_epoch_with_a_fresh_suffix() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE project_metadata (key TEXT PRIMARY KEY, value TEXT, updated_at INTEGER); \
         INSERT INTO project_metadata VALUES ('content_revision', '42', 1);",
    )
    .unwrap();

    db.execute_batch(&content_epoch_sql()).unwrap();
    let epoch: String = db
        .query_row("SELECT value FROM project_metadata WHERE key = 'content_epoch'", [], |row| row.get(0))
        .unwrap();
    assert!(epoch.starts_with("42-"));
    let suffix = &epoch[3..];
    assert_eq!(suffix.len(), 16);
    assert!(suffix.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));

    db.execute("UPDATE project_metadata SET value = '43' WHERE key = 'content_revision'", []).unwrap();
    db.execute_batch(&content_epoch_sql()).unwrap();
    let preserved: String = db
        .query_row("SELECT value FROM project_metadata WHERE key = 'content_epoch'", [], |row| row.get(0))
        .unwrap();
    assert_eq!(preserved, epoch);

    db.execute("DELETE FROM project_metadata WHERE key = 'content_epoch'", []).unwrap();
    let first_sql = content_epoch_sql();
    let second_sql = content_epoch_sql();
    assert_ne!(first_sql, second_sql);
}
