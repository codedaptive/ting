use std::path::Path;

use super::immutable_read::immutable_read;
use super::immutable_read_verdict::ImmutableRead;
use super::read_install_key_bytes::read_install_key_bytes;

pub(super) fn is_foreign_store_file_with_key(db_path: &Path, key_file: &Path) -> bool {
    if !std::fs::symlink_metadata(db_path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    let shows_ting = match immutable_read(db_path, None) {
        ImmutableRead::TingStore => true,
        ImmutableRead::NotADatabase => read_install_key_bytes(key_file)
            .is_some_and(|key| immutable_read(db_path, Some(&key)) == ImmutableRead::TingStore),
        ImmutableRead::OtherSqlite | ImmutableRead::Unknown => false,
    };
    !shows_ting
}
