// codechi:test rit
use super::spawn_detached_server;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;

#[test]
fn starts_the_binary_with_its_output_going_to_the_state_dirs_log() {
    // In a unit test the binary is the test runner, which refuses `serve --mcp` and exits at once; what this
    // checks is the spawn itself and the log it writes to.
    let tmp = TempDir::new("spawn");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    spawn_detached_server(&paths).unwrap();
    assert!(paths.log_file.exists());
}
