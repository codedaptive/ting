//! A tree of owned bytes and explicit timestamps. Directories exist when they have children.

mod discovery;
mod scope;

use shared_model::Language;
use source_api::{SourceLanguage, SourceRead, SourceSettings};
use source_data::{BoundedSource, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use source_data::{ParsedConfig, PROJECT_CONFIG_FILENAME};
use source_data::ScanConfig;
use source_model::{decode_settings, project_language, project_source};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// A source tree independent of the host's current directory and file system.
#[derive(Default)]
pub struct MemorySource {
    files: BTreeMap<PathBuf, RwLock<(Vec<u8>, i64)>>,
    links: BTreeMap<PathBuf, PathBuf>,
    tracked: HashSet<PathBuf>,
}

impl MemorySource {
    /// Add or replace a file at its full path. Time is in milliseconds since the epoch.
    pub fn insert(&mut self, path: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>, modified_at: i64) {
        let path = path.into();
        self.links.remove(&path);
        self.files.insert(path, RwLock::new((bytes.into(), modified_at)));
    }

    /// Mark a full path as tracked by its repository, even when a nested rule ignores it.
    pub fn track(&mut self, path: impl Into<PathBuf>) {
        self.tracked.insert(path.into());
    }

    /// Replace a file with a symbolic link. Both paths are full paths in this tree.
    pub fn symlink(&mut self, path: impl Into<PathBuf>, target: impl Into<PathBuf>) {
        let path = path.into();
        self.files.remove(&path);
        self.links.insert(path, target.into());
    }

    fn resolve<'a>(&'a self, mut path: &'a Path) -> io::Result<&'a Path> {
        if path.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "path contains a NUL byte"));
        }
        let mut remaining = self.links.len();
        while let Some(target) = self.links.get(path) {
            remaining = remaining.checked_sub(1).ok_or_else(|| io::Error::other("symbolic link loop"))?;
            path = target;
        }
        Ok(path)
    }

    fn entry(&self, path: &Path) -> io::Result<&RwLock<(Vec<u8>, i64)>> {
        let path = self.resolve(path)?;
        self.files.get(path).ok_or_else(|| {
            if self.files.keys().chain(self.links.keys()).any(|file| file.starts_with(path)) {
                io::ErrorKind::InvalidInput.into()
            } else {
                io::ErrorKind::NotFound.into()
            }
        })
    }

    fn settings(&self, root: &Path) -> ParsedConfig {
        self.files
            .get(&root.join(PROJECT_CONFIG_FILENAME))
            .and_then(|file| decode_settings(&file.read().unwrap().0).map(|(config, _)| config))
            .unwrap_or_default()
    }

    fn markers<'a>(&'a self, root: &'a Path) -> impl Fn(&str) -> bool + 'a {
        move |marker| self.files.contains_key(&root.join(marker))
    }
}

fn file_stat((bytes, modified_at): &(Vec<u8>, i64)) -> SourceStat {
    SourceStat { size: bytes.len() as u64, modified_at: *modified_at }
}

impl SourceRead for MemorySource {
    fn stat(&self, path: &Path) -> io::Result<SourceStat> {
        let file = self.entry(path)?.read().unwrap();
        Ok(file_stat(&file))
    }

    fn exists(&self, path: &Path) -> bool {
        self.resolve(path).is_ok_and(|real| self.files.keys().chain(self.links.keys()).any(|p| p.starts_with(real)))
    }

    fn entry_missing(&self, path: &Path) -> bool {
        !self.links.contains_key(path) && self.entry(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    }

    fn path_within_root(&self, root: &Path, file: &str) -> Option<PathBuf> {
        let root = shared_paths::resolve_path(Path::new(""), root);
        let path = shared_paths::resolve_path(&root, Path::new(file));
        if !path.starts_with(&root) {
            return None;
        }
        let real = shared_paths::resolve_path(Path::new(""), self.resolve(&path).ok()?);
        let exists = self.files.keys().chain(self.links.keys()).any(|p| p.starts_with(&real));
        (real.starts_with(root) && exists).then_some(real)
    }

    fn read_unbounded_source(&self, path: &Path) -> io::Result<Vec<u8>> {
        Ok(self.entry(path)?.read().unwrap().0.clone())
    }

    fn read_bounded_source(&self, path: &Path) -> io::Result<BoundedSource> {
        let file = self.entry(path)?.read().unwrap();
        let stat = file_stat(&file);
        let bytes = (stat.size <= MAX_SOURCE_FILE_SIZE_BYTES).then(|| file.0.clone());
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
