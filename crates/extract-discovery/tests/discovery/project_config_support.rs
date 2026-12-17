//! Helpers for the project config integration tests: a config written into a throwaway tree, file times, the lock that
//! serializes tests on the process-wide cache, and checks on a scanned file list.

use std::collections::HashMap;
use std::fs::{self, FileTimes};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

use serde_json::Value;
use ::source_data::PROJECT_CONFIG_FILENAME;
use ::shared_model::Language;

static CACHE_LOCK: Mutex<()> = Mutex::new(());

/// Held by a test that writes through the cache or depends on what it holds: such tests run one at a time.
pub fn cache_lock() -> MutexGuard<'static, ()> {
    CACHE_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The config file's path under `root`.
pub fn config_path(root: &Path) -> PathBuf {
    root.join(PROJECT_CONFIG_FILENAME)
}

/// Writes `text` as the root's `ccting.json`.
pub fn write_config(root: &Path, text: &str) {
    fs::write(config_path(root), text).unwrap();
}

/// Writes `value` as the root's `ccting.json` using compact serde_json output.
pub fn write_json(root: &Path, value: &Value) {
    write_config(root, &value.to_string());
}

/// The config file's text.
pub fn read_config(root: &Path) -> String {
    fs::read_to_string(config_path(root)).unwrap()
}

/// Sets a file's modification time, so a test changes a config's mtime without waiting.
pub fn set_mtime(path: &Path, when: SystemTime) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(when)).unwrap();
}

/// A file's modification time.
pub fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

/// Owned strings from string literals, in order.
pub fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// An extension map from pairs.
pub fn language_map(pairs: &[(&str, Language)]) -> HashMap<String, Language> {
    pairs.iter().map(|(ext, language)| (ext.to_string(), *language)).collect()
}
