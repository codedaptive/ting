use std::path::Path;

use persistence_kit::sqlite_open_v2;
use rusqlite::types::Value;
use rusqlite::{Connection, Error, ErrorCode, OpenFlags, OptionalExtension};

use super::immutable_read_verdict::ImmutableRead;
use super::immutable_uri::immutable_uri;
use crate::schema::STORE_KIT_ID;

pub(super) fn immutable_read(db_path: &Path, key: Option<&[u8; 32]>) -> ImmutableRead {
    let Some(uri) = immutable_uri(db_path) else {
        return ImmutableRead::Unknown;
    };
    crate::sqlite_memstatus_off();
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let Ok(Ok(connection)) = sqlite_open_v2(&uri, flags) else {
        return ImmutableRead::Unknown;
    };
    if let Some(key) = key {
        let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        if connection.execute_batch(&format!("PRAGMA key = \"x'{hex}'\";")).is_err() {
            return ImmutableRead::Unknown;
        }
    }
    match connection.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get::<_, i64>(0)) {
        Ok(_) => match has_store_version(&connection) {
            Ok(true) => ImmutableRead::TingStore,
            Ok(false) => ImmutableRead::OtherSqlite,
            Err(_) => ImmutableRead::Unknown,
        },
        Err(Error::SqliteFailure(error, _)) if error.code == ErrorCode::NotADatabase => ImmutableRead::NotADatabase,
        Err(_) => ImmutableRead::Unknown,
    }
}

fn has_store_version(connection: &Connection) -> rusqlite::Result<bool> {
    let ledger = connection
        .query_row(
            "SELECT 1 FROM main.sqlite_master \
             WHERE type = 'table' AND name = '_storagekit_migrations' COLLATE NOCASE LIMIT 1",
            [],
            |_| Ok(()),
        )
        .optional()?;
    if ledger.is_none() {
        return Ok(false);
    }
    let version = connection
        .query_row(
            "SELECT \"version\" FROM \"_storagekit_migrations\" WHERE \"kit_id\" = ?1",
            [STORE_KIT_ID],
            |row| row.get::<_, Value>(0),
        )
        .optional()?;
    Ok(matches!(version, Some(Value::Integer(version)) if i32::try_from(version).is_ok_and(|version| version != 0)))
}
