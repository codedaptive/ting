// codechi:test rit
//! jin.toml names thirteen harness checks (`kind = "command"`) and the validation check, each running one
//! `--ignored --exact` test path. A `cargo test` whose `--exact` filter matches no test runs nothing and exits 0, and a
//! command check reads proven on that exit. So each such path must be an #[ignore] test of this very binary, which its
//! own `--list --ignored` shows.
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn each_harness_check_names_an_ignored_test_of_this_binary() {
    let jin = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/jin.toml")).unwrap();
    let paths: Vec<&str> = jin
        .lines()
        .filter(|line| line.starts_with("run") && line.contains("--ignored --exact"))
        .filter_map(|line| line.trim_end().trim_end_matches('"').split_whitespace().last())
        .collect();
    assert_eq!(paths.len(), 14, "{paths:?}");
    let listed = Command::new(std::env::current_exe().unwrap()).args(["--list", "--ignored"]).output().unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    for path in paths {
        assert!(listed.lines().any(|line| line == format!("{path}: test")), "{path} is not listed:\n{listed}");
    }
}
