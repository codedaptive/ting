use std::io;
use std::path::Path;

use ::store::location::{database_path_in, has_foreign_db_file_in, remove_database_files, REBUILD_FOLDER};
use crate::discard_index;
use crate::sink_warning;
use ::search::search::corpus::SearchWriter;

pub fn discard_project_index(db_path: &Path) -> io::Result<Option<String>> {
    if foreign_index_path(db_path) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a Ting index; discard left it untouched", db_path.display()),
        ));
    }
    remove_database_files(db_path)?;
    if !db_path.parent().is_some_and(Path::is_dir) {
        return Ok(None);
    }
    let mut search = match SearchWriter::open(db_path) {
        Ok(writer) => writer,
        Err(error) => return Ok(Some(sink_warning("open", &error))),
    };
    discard_index(db_path, &mut search)
}

fn foreign_index_path(db_path: &Path) -> bool {
    let Some(dir) = db_path.parent() else {
        return false;
    };
    let (Some(root), Some(folder)) = (dir.parent(), dir.file_name().and_then(|name| name.to_str())) else {
        return false;
    };
    folder != REBUILD_FOLDER
        && database_path_in(root, Some(folder)) == db_path
        && has_foreign_db_file_in(root, Some(folder))
}
