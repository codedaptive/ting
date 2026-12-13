//! The remedy `init` prints after refusing a database file the store reports as foreign.

use ::shared::PROGRAM_NAME;
use std::path::Path;

/// The EE Kit's key file, kept beside the index it encrypts.
const KEY_FILE_NAME: &str = "db.key";

/// The Info line `init` prints after refusing a foreign database file in `data_dir`. The EE Kit keys an index with
/// `db.key` beside it, and the store reports an index it cannot open with its key as foreign; moving or deleting
/// the file would destroy it. Three cases, in order:
/// - a `db.key` entry is present: the line says to restore the key the index was made with first;
/// - `key_refused` (the store's `has_key_refused_db_file` answer) without a `db.key`: the line hedges, since that
///   answer is true both for an encrypted index whose key is lost and for a nonempty file that is not a database,
///   and the Kit cannot tell them apart: restore the key if it is encrypted, otherwise move the file aside;
/// - neither: the line says to move or delete the file.
///
/// It only stats the key's entry and opens no descriptor on the key or the index: closing a descriptor on the index
/// file would drop a live connection's POSIX locks.
pub fn foreign_db_remedy(data_dir: &Path, key_refused: bool) -> String {
    if std::fs::symlink_metadata(data_dir.join(KEY_FILE_NAME)).is_ok() {
        return format!(
            "It may be an encrypted index: restore the db.key it was made with in {} before moving or deleting that file, then run \"{PROGRAM_NAME} init\" again.",
            data_dir.display()
        );
    }
    if key_refused {
        return format!(
            "If this is an encrypted index, restore its db.key in {}; otherwise move that file aside. Then run \"{PROGRAM_NAME} init\" again.",
            data_dir.display()
        );
    }
    format!("Move or delete that file, then run \"{PROGRAM_NAME} init\" again.")
}
