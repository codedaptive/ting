// codechi:test rit
use std::ffi::OsString;
use std::path::PathBuf;

use super::connect_queue_file::connect_queue_file;
use super::BuilderQueueError;
use ::repo_state::git::temp_dir;

#[test]
fn connects_creating_the_file_and_its_folder() {
    let dir = temp_dir("queue-connect");
    let path = dir.join("state").join("q.db");
    connect_queue_file(&path).unwrap();
    assert!(path.is_file());
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_refused() {
    use std::os::unix::ffi::OsStringExt;
    let path = PathBuf::from(OsString::from_vec(b"/tmp/\xff/q.db".to_vec()));
    assert_eq!(connect_queue_file(&path).err(), Some(BuilderQueueError::InvalidPath { path }));
}
