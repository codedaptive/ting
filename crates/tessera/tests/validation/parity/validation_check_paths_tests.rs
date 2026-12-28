// codechi:test rit
use std::process::Command;

use super::jin_ignored_paths::jin_ignored_paths;

#[test]
fn each_validation_check_names_an_ignored_test_of_this_binary() {
    let paths = jin_ignored_paths("validation");
    assert_eq!(
        paths,
        vec!["parity::cleanup::inspection_stall_tests::cleanup_inspection_stop_with_a_stall_tolerant_test_clock_survives_a_sigstop_longer_than_the_budget".to_string()]
    );
    let listed = Command::new(std::env::current_exe().unwrap())
        .args(["--list", "--ignored"])
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    for path in paths {
        assert!(
            listed.lines().any(|line| line == format!("{path}: test")),
            "{path} is not listed:\n{listed}"
        );
    }
}
