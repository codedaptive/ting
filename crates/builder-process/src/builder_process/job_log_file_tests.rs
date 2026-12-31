// codechi:test rit
use std::fs;

use super::job_log_file::job_log_file;
use ::repo_state::git::temp_dir;

#[test]
fn lines_are_appended_with_their_newlines() {
    let dir = temp_dir("job-log-append");
    let file = dir.join("builder.log");
    fs::write(&file, "earlier\n").unwrap();
    let log = job_log_file(file.clone(), 1024);
    log("one");
    log("two");
    assert_eq!(fs::read_to_string(&file).unwrap(), "earlier\none\ntwo\n");
}

#[test]
fn past_the_bound_the_file_moves_to_dot_one_and_a_new_one_starts() {
    let dir = temp_dir("job-log-rotate");
    let file = dir.join("builder.log");
    let old = dir.join("builder.log.1");
    fs::write(&old, "oldest\n").unwrap();
    let log = job_log_file(file.clone(), 10);
    log("0123456789");
    assert_eq!(fs::read_to_string(&old).unwrap(), "0123456789\n", "the older .1 is replaced");
    assert!(!file.exists());
    log("next");
    assert_eq!(fs::read_to_string(&file).unwrap(), "next\n");
}

#[test]
fn a_file_already_past_the_bound_is_moved_first() {
    let dir = temp_dir("job-log-start");
    let file = dir.join("builder.log");
    fs::write(&file, "a long earlier log\n").unwrap();
    let log = job_log_file(file.clone(), 5);
    assert_eq!(fs::read_to_string(dir.join("builder.log.1")).unwrap(), "a long earlier log\n");
    log("x");
    assert_eq!(fs::read_to_string(&file).unwrap(), "x\n");
}

#[test]
fn a_line_that_cannot_be_written_is_dropped_quietly() {
    let dir = temp_dir("job-log-unwritable");
    let log = job_log_file(dir.join("missing").join("builder.log"), 1024);
    log("lost");
    assert!(!dir.join("missing").exists());
}
