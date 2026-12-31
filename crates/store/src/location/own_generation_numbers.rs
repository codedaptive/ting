use std::io;
use std::path::Path;

use super::IdentityName;

pub fn own_generation_numbers(index_dir: &Path) -> io::Result<Vec<u64>> {
    let entries = match index_dir.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut numbers = Vec::new();
    for entry in entries {
        let entry = entry?;
        if let Some(IdentityName::Own(own)) = IdentityName::of(&entry.path()) {
            if entry.file_type()?.is_file() {
                numbers.push(own.generation);
            }
        }
    }
    numbers.sort_unstable();
    Ok(numbers)
}
