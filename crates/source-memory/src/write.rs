use crate::MemorySource;
use source_api::SourceSettingsWrite;
use source_data::PROJECT_CONFIG_FILENAME;
use source_model::merge_patterns;
use std::{io, path::Path};

impl MemorySource {
    /// Remove a file or link without touching its target or any children.
    pub fn remove(&mut self, path: &Path) -> bool {
        self.files.remove(path).is_some() || self.links.remove(path).is_some()
    }

    /// Update a file through an open project. Follow links and leave the tree structure intact.
    pub fn overwrite(&self, path: &Path, bytes: impl Into<Vec<u8>>, modified_at: i64) -> io::Result<()> {
        *self.entry(path)?.write().unwrap() = (bytes.into(), modified_at);
        Ok(())
    }
}

impl SourceSettingsWrite for MemorySource {
    fn add_include_ignored_patterns(&mut self, root: &Path, patterns: &[String]) -> io::Result<usize> {
        let path = root.join(PROJECT_CONFIG_FILENAME);
        let file = self.files.get(&path).map(|file| file.read().unwrap());
        if file.is_none() && !self.files.keys().any(|file| file.starts_with(root)) {
            return Err(io::ErrorKind::NotFound.into());
        }
        let (text, added) = merge_patterns(file.as_ref().map(|f| f.0.as_slice()), patterns)?;
        let time = file.map_or(0, |f| f.1.saturating_add(1));
        self.insert(path, text, time);
        Ok(added)
    }
}
