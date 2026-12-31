use super::set_writer_state_dir::writer_state_dir;
use super::set_writer_state_dir;
use std::path::Path;

#[test]
fn first_writer_state_dir_wins() {
    set_writer_state_dir(Path::new("/s"));
    set_writer_state_dir(Path::new("/other"));
    assert_eq!(writer_state_dir().as_deref(), Some("/s"));
}
