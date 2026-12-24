use std::io;
use std::path::Path;

use super::ensure_gitignore::ensure_gitignore;
use super::index_dir_in::index_dir_in;
use super::is_initialized_in::is_initialized_in;
use super::GITIGNORE_FILENAME;

pub fn create_directory_in(project_root: &Path, folder: Option<&str>) -> io::Result<()> {
    if is_initialized_in(project_root, folder) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "Ting already initialized in {}",
                project_root.display()
            ),
        ));
    }
    let directory = index_dir_in(project_root, folder);
    std::fs::create_dir_all(&directory)?;
    let _ = ensure_gitignore(&directory.join(GITIGNORE_FILENAME));
    Ok(())
}
