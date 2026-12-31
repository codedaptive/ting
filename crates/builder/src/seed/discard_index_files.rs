use std::io::{Error, ErrorKind};
use std::path::Path;

use store::location::database_path_in;

use super::clear_data_folder::clear_data_folder;
use crate::folder::{foreign_index_refusal, index_folder};

pub(crate) fn discard_index_files(root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    let data_folder = index_folder(folder);
    let db = database_path_in(root, data_folder.as_deref());
    if !db.exists() {
        return Ok(());
    }
    if let Some(message) = foreign_index_refusal(root, data_folder.as_deref(), "registration") {
        return Err(Error::new(ErrorKind::InvalidData, message));
    }
    if db.parent().is_some_and(clear_data_folder) {
        return Ok(());
    }
    Err(Error::other(format!("could not remove the index of {}", root.display())))
}
