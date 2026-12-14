use crate::error::SeedError;
use builder_folder::index_folder;
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use store_location::{classify_db_file, database_path_in, DbFileKind};
use store_handle::Store;

/// The `project_metadata` key of the seed nonce (the fork's `SEED_NONCE_KEY`, project-registry.ts:408).
pub const SEED_NONCE_KEY: &str = "seed_nonce";

/// The seed nonce in `root`'s index database in `folder` (None is the default folder, `index_folder`), read through
/// a reader: None when there is no database, the path is not a file holding a store version (a directory, a file
/// that is not SQLite, a SQLite file with no store version), it holds no nonce or an empty one, or it cannot be read, since an unreadable database never proves it is the
/// seeded one. The fork's `readSeedNonce`; it reads any SQLite file, where this reads only a store. The reader is
/// dropped before this returns.
pub fn read_seed_nonce(root: &Path, folder: Option<&str>) -> Option<String> {
    let db = database_path_in(root, index_folder(folder).as_deref());
    let Ok(DbFileKind::StoreVersion(_)) = classify_db_file(&db) else {
        return None;
    };
    Store::open_reader(&db).ok()?.metadata(SEED_NONCE_KEY).ok().flatten().filter(|nonce| !nonce.is_empty())
}

/// Write a fresh random nonce under `SEED_NONCE_KEY` into the `project_metadata` of the database `db_file` and
/// return it (the fork's `stampSeedNonce`, project-registry.ts:410-441). A seed stamps its staged copy before
/// linking it into place, so no reader sees the database without it; a nonce copied from the source is replaced.
/// In the same open it sets the copied-in mark (`Store::mark_copied_in`, server spec rule 55), so the copy reads as
/// copied in until its catch-up finishes. The TRUNCATE checkpoint moves both rows from the WAL into the main file,
/// the one file a seed links into place. Refuses a missing file, which `Store::open_writer` would create as an empty
/// database.
pub fn stamp_seed_nonce(db_file: &Path) -> Result<String, SeedError> {
    if !db_file.is_file() {
        return Err(SeedError::Io(format!("{} does not exist", db_file.display())));
    }
    let nonce = nonce_hex(&random_bytes::<16>()?);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
    let store = Store::open_writer(db_file)?;
    store.set_metadata(SEED_NONCE_KEY, &nonce, now_ms)?;
    store.mark_copied_in(now_ms)?;
    // The outcome is not checked: another connection on the file could hold the
    // checkpoint off; closing this one (the store drops here) checkpoints again only if it is the file's last.
    let _ = store.truncate_wal();
    Ok(nonce)
}

/// Each byte as two lowercase hex digits, in order (the fork's `randomBytes(..).toString('hex')`).
pub fn nonce_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `N` bytes from the system's random source (the fork's `crypto.randomBytes`). Read from `/dev/urandom` because
/// no workspace crate depends on a random-number crate and the hash-of-clock ids `new_job_id` makes are unique, not
/// unpredictable; a seed nonce tells one index from another a process may plant, so it must not be guessable.
pub(crate) fn random_bytes<const N: usize>() -> std::io::Result<[u8; N]> {
    let mut bytes = [0; N];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}
