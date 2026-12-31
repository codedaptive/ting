use std::path::{Component, Path, PathBuf};

use super::{memory_entry::MemoryEntry, MemoryFileSource};
use crate::FileSourceError;

impl MemoryFileSource {
    pub(super) fn entry_at(&self, path: &Path) -> Result<(PathBuf, &MemoryEntry), FileSourceError> {
        if path
            .as_os_str()
            .as_encoded_bytes()
            .last()
            .is_some_and(|&byte| std::path::is_separator(char::from(byte)))
        {
            return match self.resolve(path)? {
                directory @ (_, MemoryEntry::Dir) => Ok(directory),
                _ => Err(FileSourceError::NotADirectory),
            };
        }
        let mut components = path.components();
        let Some(Component::Normal(name)) = components.next_back() else {
            return self.resolve(path);
        };
        if path == self.root {
            return self.resolve(path);
        }
        let (parent, entry) = self.resolve(components.as_path())?;
        if !matches!(entry, MemoryEntry::Dir) {
            return Err(FileSourceError::NotADirectory);
        }
        let path = parent.join(name);
        let entry = self.entries.get(&path).ok_or(FileSourceError::NotFound)?;
        Ok((path, entry))
    }
}
