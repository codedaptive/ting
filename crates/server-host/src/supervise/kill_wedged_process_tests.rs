#![cfg(unix)]
// codechi:test zut

use super::kill_wedged_process;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::time::Duration;

#[test]
fn the_wedged_process_is_killed_outright() {
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    kill_wedged_process(child.id(), Duration::from_secs(60));
    assert_eq!(child.wait().unwrap().signal(), Some(libc::SIGKILL));
}
