// codechi:test zut

use std::os::unix::fs::FileTypeExt;

use super::{make_fifo, TempDir};

#[test]
fn make_fifo_makes_a_named_pipe() {
    let dir = TempDir::new("make-fifo-test");
    let path = dir.join("pipe");
    make_fifo(&path);
    let file_type = std::fs::symlink_metadata(&path).unwrap().file_type();
    assert!(file_type.is_fifo());
    assert!(!file_type.is_file());
}
