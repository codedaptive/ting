use crate::MemorySource;
use source_api::SourceSettingsWrite;
use source_data::PROJECT_CONFIG_FILENAME;
use source_model::merge_patterns;
use std::{io, path::Path};

impl SourceSettingsWrite for MemorySource {
    fn add_include_ignored_patterns(&mut self, root: &Path, patterns: &[String]) -> io::Result<usize> {
        let path = root.join(PROJECT_CONFIG_FILENAME);
        let (bytes, time) = match self.files.get(&path) {
            Some((bytes, time)) => (Some(bytes.as_slice()), time.saturating_add(1)),
            None if self.files.keys().any(|file| file.starts_with(root)) => (None, 0),
            None => return Err(io::ErrorKind::NotFound.into()),
        };
        let (text, added) = merge_patterns(bytes, patterns)?;
        self.insert(path, text, time);
        Ok(added)
    }
}
