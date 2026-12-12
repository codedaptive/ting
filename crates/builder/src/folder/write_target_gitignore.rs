use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use store::location::GITIGNORE_CONTENT;

pub(crate) fn write_target_gitignore(dir: &Path) -> io::Result<bool> {
    let mut file = match File::create_new(dir.join(".gitignore")) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    };
    file.write_all(GITIGNORE_CONTENT.as_bytes())?;
    Ok(true)
}
