#![cfg(unix)]
// codechi:test rit

use super::process_start_time;
use ::shared::test_pids::dead_pid;
use std::process::Command;

#[test]
fn a_live_process_has_one_start_time_and_a_dead_one_none() {
    let mine = process_start_time(std::process::id()).expect("this process's start time");
    assert_eq!(process_start_time(std::process::id()), Some(mine.clone()));
    assert_eq!(process_start_time(dead_pid()), None);
    let mut child = Command::new("sleep").arg("5").spawn().unwrap();
    let theirs = process_start_time(child.id());
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(theirs.is_some());
}
