use std::fs::{self, FileTimes};
use std::path::Path;
use std::time::SystemTime;

pub fn set_mtime(path: &Path, when: SystemTime) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_times(FileTimes::new().set_modified(when)).unwrap();
}
