use ::shared::FileRecord;
use ::source_files::hash_content;
use ::source_files::oversize_stamp;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use std::fs::{File, OpenOptions};
use std::io::{self, Read};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Port of grep-core.ts `matchesRow`: a nonblocking open where the platform has O_NONBLOCK (unix), descriptor stat,
/// then a bounded content hash if needed.
pub fn file_matches_row(abs: &Path, row: &FileRecord) -> io::Result<bool> {
    let file = open_nonblocking(abs)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(false);
    }
    let modified = match metadata.modified()?.duration_since(UNIX_EPOCH) {
        Ok(duration) => i128::try_from(duration.as_millis()).map_err(io::Error::other)?,
        Err(error) => {
            // mtime floors toward negative infinity, including fractional milliseconds before the epoch.
            let duration = error.duration();
            -i128::try_from(duration.as_nanos().div_ceil(1_000_000)).map_err(io::Error::other)?
        }
    };
    if metadata.len() == row.size && modified == i128::from(row.modified_at) {
        return Ok(true);
    }
    if metadata.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(hash_content(&oversize_stamp(metadata.len())) == row.content_hash);
    }
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_FILE_SIZE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_err(io::Error::other)? > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(false);
    }
    Ok(hash_content(&String::from_utf8_lossy(&bytes)) == row.content_hash)
}

#[cfg(unix)]
fn open_nonblocking(abs: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(abs)
}

/// Windows `FILE_FLAG_BACKUP_SEMANTICS`, without which `CreateFileW` refuses to open a directory.
#[cfg(windows)]
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

#[cfg(windows)]
fn open_nonblocking(abs: &Path) -> io::Result<File> {
    // grep-core.ts:824-827 opens through libuv, which sets FILE_FLAG_BACKUP_SEMANTICS: a directory opens and its
    // isFile check answers false instead of the open failing with access denied.
    OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(abs)
}

#[cfg(not(any(unix, windows)))]
fn open_nonblocking(abs: &Path) -> io::Result<File> {
    // grep-core.ts:824 adds O_NONBLOCK only where the platform defines it; elsewhere it is a plain read-only open.
    OpenOptions::new().read(true).open(abs)
}
