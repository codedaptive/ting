// codechi:test rit
use std::process::Command;

use crate::jin_ignored_paths::jin_ignored_paths;

#[test]
fn each_harness_check_names_an_ignored_test_of_this_binary() {
    let paths = jin_ignored_paths("parity");
    assert_eq!(paths.len(), 14, "{paths:?}");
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
