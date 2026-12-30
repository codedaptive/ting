//! Processes a test started, plus the pid a hanging fake `daemon --stop` wrote to `<root>/fake/stop_pid`: all are
//! killed when the test ends, pass or fail. Declare it after the TestDir so it drops first.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub struct Leftovers {
    pub root: PathBuf,
    pub pids: Vec<u32>,
}

impl Drop for Leftovers {
    fn drop(&mut self) {
        let stop_pid = fs::read_to_string(self.root.join("fake/stop_pid")).unwrap_or_default();
        let pids = self
            .pids
            .iter()
            .map(u32::to_string)
            .chain(stop_pid.split_whitespace().map(str::to_string));
        for pid in pids {
            let _ = Command::new("kill").args(["-9", &pid]).output();
        }
    }
}
