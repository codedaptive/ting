use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ::search::search::corpus::SearchWriter;
use ::store::location::{rebuild_entry_of, REBUILD_FOLDER};

use crate::seed::{clear_rebuild_folder, kept_rebuild_stores};

pub fn build_beside<T, E, B, F>(db: &Path, build: B, fail: F) -> Result<T, E>
where
    B: FnOnce(&Path) -> Result<T, E>,
    F: Fn(io::Error) -> E,
{
    let beside = db.with_file_name(REBUILD_FOLDER);
    let beside_db = beside.join(db.file_name().unwrap_or_default());
    prepare_folder(&beside, &beside_db).map_err(&fail)?;
    let outcome = build(&beside_db).and_then(|result| install(db, &beside, &beside_db).map(|()| result).map_err(fail));
    let _ = remove_file(&beside_db);
    let _ = clear_rebuild_folder(&beside);
    outcome
}

fn prepare_folder(beside: &Path, beside_db: &Path) -> io::Result<()> {
    if fs::symlink_metadata(beside).is_ok_and(|found| found.is_dir()) {
        if let Some(kept) = kept_rebuild_stores(beside)?.first() {
            return Err(io::Error::other(format!("{} is kept: it is not shown to be Ting's index or has a pending log beside it; the rebuild does not build over it", kept.display())));
        }
    }
    clear_rebuild_folder(beside)?;
    let created = fs::create_dir_all(beside);
    match fs::symlink_metadata(beside) {
        Ok(found) if !found.is_dir() => {
            return Err(io::Error::other(format!("{} is not a folder", beside.display())));
        }
        _ => created?,
    }
    if fs::symlink_metadata(beside_db).is_ok() {
        return Err(io::Error::other(format!("{} is not an index file", beside_db.display())));
    }
    Ok(())
}

fn install(db: &Path, beside: &Path, beside_db: &Path) -> io::Result<()> {
    let wal = with_suffix(beside_db, "-wal");
    if fs::metadata(&wal).is_ok_and(|log| log.len() > 0) {
        return Err(io::Error::other(format!("{} still holds a write-ahead log", beside_db.display())));
    }
    remove_file(&wal)?;
    remove_file(&with_suffix(beside_db, "-shm"))?;
    let mut moves = Vec::new();
    for entry in fs::read_dir(beside)? {
        let entry = entry?;
        let name = entry.file_name();
        let foreign = !rebuild_entry_of(&name) || !entry.file_type()?.is_file();
        if foreign || entry.path() == beside_db {
            continue;
        }
        let to = db.with_file_name(name);
        refuse_unless_file(&to)?;
        moves.push((entry.path(), to));
    }
    SearchWriter::open(db).and_then(|mut search| search.discard(db)).map_err(io::Error::other)?;
    remove_file(&with_suffix(db, "-wal"))?;
    remove_file(&with_suffix(db, "-shm"))?;
    for (from, to) in moves {
        remove_file(&to)?;
        fs::rename(from, to)?;
    }
    fs::rename(beside_db, db)
}

fn refuse_unless_file(to: &Path) -> io::Result<()> {
    match fs::symlink_metadata(to) {
        Ok(found) if !found.is_file() => Err(io::Error::other(format!("{} is not a regular file", to.display()))),
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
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
