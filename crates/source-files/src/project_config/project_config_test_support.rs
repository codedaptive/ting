use std::collections::HashMap;
use std::fs::{self, FileTimes};
use std::path::Path;
use std::time::SystemTime;

pub use crate::test_support::{cache_lock, config_path, strings, write_config, TempRoot};
use ::shared::Language;

pub fn set_mtime(path: &Path, when: SystemTime) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(when)).unwrap();
}

pub fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

pub fn language_map(pairs: &[(&str, Language)]) -> HashMap<String, Language> {
    pairs.iter().map(|(ext, language)| (ext.to_string(), *language)).collect()
}
