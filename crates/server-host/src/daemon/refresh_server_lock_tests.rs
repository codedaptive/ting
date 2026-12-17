// codechi:test rit
use super::server_lock_tests::sample;
use super::{refresh_server_lock, ServerLock};
use ::shared::test_repo::TempDir;

#[test]
fn replaces_the_record_it_wrote_and_refuses_one_another_process_wrote() {
    let tmp = TempDir::new("refresh");
    let pid_file = tmp.join("server.pid");
    let initial = sample().encode();
    std::fs::write(&pid_file, &initial).unwrap();
    let mut bound = sample();
    bound.socket_path = "/tmp/fallback.sock".into();
    refresh_server_lock(&pid_file, &initial, &bound).unwrap();
    assert_eq!(
        ServerLock::decode(&std::fs::read_to_string(&pid_file).unwrap()),
        Some(bound.clone())
    );
    let err = refresh_server_lock(&pid_file, &initial, &sample()).unwrap_err();
    assert_eq!(err.to_string(), "Lost server lock ownership after binding.");
    assert_eq!(
        ServerLock::decode(&std::fs::read_to_string(&pid_file).unwrap()),
        Some(bound)
    );
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}
