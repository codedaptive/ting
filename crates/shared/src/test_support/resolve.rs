use std::path::{Component, Path, PathBuf};

use super::{memory_entry::MemoryEntry, MemoryFileSource};
use crate::FileSourceError;

impl MemoryFileSource {
    pub(super) fn resolve(&self, path: &Path) -> Result<(PathBuf, &MemoryEntry), FileSourceError> {
        let mut pending = path.to_path_buf();
        'resolve: for _ in 0..=40 {
            let mut resolved = self.root.clone();
            let mut components = pending.strip_prefix(&self.root).map_err(|_| FileSourceError::NotFound)?.components();
            while let Some(component) = components.next() {
                if component == Component::ParentDir {
                    if resolved == self.root {
                        return Err(FileSourceError::NotFound);
                    }
                    resolved.pop();
                    continue;
                }
                resolved.push(component);
                match self.entries.get(&resolved).ok_or(FileSourceError::NotFound)? {
                    MemoryEntry::Link(target) => {
                        let parent = resolved.parent().ok_or(FileSourceError::NotFound)?;
                        pending = parent.join(target).join(components.as_path());
                        continue 'resolve;
                    }
                    MemoryEntry::File(_) | MemoryEntry::Other if !components.as_path().as_os_str().is_empty() => {
                        return Err(FileSourceError::NotADirectory);
                    }
                    _ => {}
                }
            }
            let entry = self.entries.get(&resolved).ok_or(FileSourceError::NotFound)?;
            return Ok((resolved, entry));
        }
        Err(FileSourceError::Io("too many symbolic links".into()))
    }
}
