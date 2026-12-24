use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ::search::search::corpus::SearchWriter;

const BESIDE_FOLDER: &str = "rebuild";

pub(super) fn build_beside<T, E, B, F>(db: &Path, build: B, fail: F) -> Result<T, E>
where
    B: FnOnce(&Path) -> Result<T, E>,
    F: Fn(io::Error) -> E,
{
    let beside = db.with_file_name(BESIDE_FOLDER);
    let beside_db = beside.join(db.file_name().unwrap_or_default());
    remove_folder(&beside).and_then(|()| fs::create_dir_all(&beside)).map_err(&fail)?;
    let outcome =
        build(&beside_db).and_then(|result| install(db, &beside, &beside_db).map(|()| result).map_err(fail));
    let _ = remove_folder(&beside);
    outcome
}

fn install(db: &Path, beside: &Path, beside_db: &Path) -> io::Result<()> {
    let wal = with_suffix(beside_db, "-wal");
    if fs::metadata(&wal).is_ok_and(|log| log.len() > 0) {
        return Err(io::Error::other(format!("{} still holds a write-ahead log", beside_db.display())));
    }
    remove_file(&wal)?;
    remove_file(&with_suffix(beside_db, "-shm"))?;
    SearchWriter::open(db).and_then(|mut search| search.discard(db)).map_err(io::Error::other)?;
    remove_file(&with_suffix(db, "-wal"))?;
    remove_file(&with_suffix(db, "-shm"))?;
    for entry in fs::read_dir(beside)? {
        let entry = entry?;
        if entry.path() == beside_db {
            continue;
        }
        let to = db.with_file_name(entry.file_name());
        remove_file(&to)?;
        fs::rename(entry.path(), to)?;
    }
    fs::rename(beside_db, db)
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn remove_folder(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
