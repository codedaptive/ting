//! A tree of owned bytes and explicit timestamps. Directories exist when they have children.

mod discovery;
mod scope;

use shared_model::Language;
use source_api::{SourceLanguage, SourceRead, SourceSettings};
use source_data::{BoundedSource, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use source_data::{ParsedConfig, PROJECT_CONFIG_FILENAME};
use source_model::ScanConfig;
use source_model::{decode_settings, project_language, project_source};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};

/// A source tree independent of the host's current directory and file system.
#[derive(Default)]
pub struct MemorySource {
    files: BTreeMap<PathBuf, (Vec<u8>, i64)>,
}

impl MemorySource {
    /// Add or replace a file at its full path. Time is in milliseconds since the epoch.
    pub fn insert(&mut self, path: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>, modified_at: i64) {
        self.files.insert(path.into(), (bytes.into(), modified_at));
    }

    fn entry(&self, path: &Path) -> io::Result<&(Vec<u8>, i64)> {
        self.files.get(path).ok_or_else(|| {
            if self.files.keys().any(|file| file.starts_with(path)) {
                io::ErrorKind::InvalidInput.into()
            } else {
                io::ErrorKind::NotFound.into()
            }
        })
    }

    fn settings(&self, root: &Path) -> ParsedConfig<shared_model::Language> {
        self.files
            .get(&root.join(PROJECT_CONFIG_FILENAME))
            .and_then(|(bytes, _)| decode_settings(bytes).map(|(config, _)| config))
            .unwrap_or_default()
    }

    fn markers<'a>(&'a self, root: &'a Path) -> impl Fn(&str) -> bool + 'a {
        move |marker| self.files.contains_key(&root.join(marker))
    }
}

impl SourceRead for MemorySource {
    fn stat(&self, path: &Path) -> io::Result<SourceStat> {
        let (bytes, modified_at) = self.entry(path)?;
        Ok(SourceStat {
            size: bytes.len() as u64,
            modified_at: *modified_at,
        })
    }

    fn read_bounded_source(&self, path: &Path) -> io::Result<BoundedSource> {
        let stat = self.stat(path)?;
        let bytes = if stat.size <= MAX_SOURCE_FILE_SIZE_BYTES {
            Some(self.entry(path)?.0.clone())
        } else {
            None
        };
        Ok(BoundedSource { stat, bytes })
    }
}

impl SourceSettings for MemorySource {
    fn load_scan_config(&self, root: &Path) -> ScanConfig {
        self.settings(root).scan
    }

    fn load_deprioritize_patterns(&self, root: &Path) -> Vec<String> {
        self.settings(root).deprioritize
    }
}

impl SourceLanguage for MemorySource {
    fn is_source_file(&self, root: &Path, relative: &str, overrides: Option<&HashMap<String, Language>>) -> bool {
        project_source(relative, overrides, self.markers(root))
    }

    fn detect_language(
        &self,
        root: &Path,
        relative: &str,
        source: Option<&str>,
        overrides: Option<&HashMap<String, Language>>,
    ) -> Language {
        project_language(relative, source, overrides, self.markers(root))
    }
}

mod project;
mod write;
