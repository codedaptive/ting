use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::Value;
use ::source_files::test_support::{config_path, write_config};
use ::shared::Language;

pub fn write_json(root: &Path, value: &Value) {
    write_config(root, &value.to_string());
}

pub fn read_config(root: &Path) -> String {
    fs::read_to_string(config_path(root)).unwrap()
}

pub fn language_map(pairs: &[(&str, Language)]) -> HashMap<String, Language> {
    pairs.iter().map(|(ext, language)| (ext.to_string(), *language)).collect()
}

pub fn has(files: &[String], rel: &str) -> bool {
    files.iter().any(|file| file == rel)
}

pub fn under(files: &[String], prefix: &str) -> bool {
    files.iter().any(|file| file.starts_with(prefix))
}
