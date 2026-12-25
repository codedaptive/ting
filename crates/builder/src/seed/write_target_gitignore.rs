use std::io::{ErrorKind, Write};
use std::path::Path;

use store::location::GITIGNORE_CONTENT;

pub(crate) fn write_target_gitignore(target_dir: &Path) -> std::io::Result<()> {
    match std::fs::OpenOptions::new().write(true).create_new(true).open(target_dir.join(".gitignore")) {
        Ok(mut file) => file.write_all(GITIGNORE_CONTENT.as_bytes()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
}
