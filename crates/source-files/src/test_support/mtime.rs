use std::fs;
use std::path::Path;
use std::time::SystemTime;

pub fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}
