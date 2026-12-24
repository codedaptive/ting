use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use super::header_verdict::HeaderVerdict;
use super::is_foreign_db_file::is_foreign_db_file;
use super::sidecar_path::sidecar_path;
use super::sqlite_header_verdict::sqlite_header_verdict;
use super::INSTALL_KEY_FILE;

pub(super) fn is_foreign_store_file(path: &Path) -> bool {
    if !std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    let Ok(head) = file_head(path) else {
        return true;
    };
    match sqlite_header_verdict(&head) {
        HeaderVerdict::ValidSqlite => false,
        HeaderVerdict::InvalidSqlite => true,
        HeaderVerdict::NoSqliteHeader => {
            !std::fs::metadata(path.with_file_name(INSTALL_KEY_FILE)).is_ok_and(|metadata| metadata.is_file())
                || std::fs::symlink_metadata(sidecar_path(path, "-journal")).is_ok()
                || is_foreign_db_file(path)
        }
    }
}

fn file_head(path: &Path) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    File::open(path)?.take(100).read_to_end(&mut head)?;
    Ok(head)
}
