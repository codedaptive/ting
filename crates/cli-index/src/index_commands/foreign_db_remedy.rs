//! The remedy `init` prints after refusing a database file the store reports as foreign.

use ::shared::PROGRAM_NAME;
use ::store::location::INSTALL_KEY_FILE;
use std::path::Path;

pub(crate) fn foreign_db_remedy(data_dir: &Path, key_refused: bool) -> String {
    if std::fs::symlink_metadata(data_dir.join(INSTALL_KEY_FILE)).is_ok() {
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
