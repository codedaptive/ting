// codechi:test rit
use super::remove_own_server_lock;
use super::server_lock_tests::sample;
use ::shared::test_repo::TempDir;

#[test]
fn removes_only_a_lock_naming_the_pid() {
    let tmp = TempDir::new("remove-lock");
    let pid_file = tmp.join("server.pid");
    std::fs::write(&pid_file, sample().encode()).unwrap();
    remove_own_server_lock(&pid_file, 7);
    assert!(pid_file.exists());
    remove_own_server_lock(&pid_file, 42);
    assert!(!pid_file.exists());
    remove_own_server_lock(&pid_file, 42);
}
