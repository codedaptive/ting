use std::fs;
use std::path::Path;

use super::config_path;

pub fn write_config(root: &Path, text: &str) {
    fs::write(config_path(root), text).unwrap();
}
