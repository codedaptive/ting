use super::spawn_detached_server;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;

#[test]
fn starts_the_binary_with_its_output_going_to_the_state_dirs_log() {
    let tmp = TempDir::new("spawn");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    spawn_detached_server(&paths).unwrap();
    assert!(paths.log_file.exists());
}
