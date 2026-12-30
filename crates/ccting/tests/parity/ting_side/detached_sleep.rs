//! A live process this test does not parent: `sh` backgrounds a sleep and exits, so the sleep is reparented and a
//! zombie can never make it look alive. Returns its pid; the test's `Leftovers` kills it.
use std::process::Command;

pub fn detached_sleep() -> u32 {
    let out = Command::new("sh")
        .args(["-c", "sleep 120 >/dev/null 2>&1 </dev/null & echo $!"])
        .output()
        .expect("sh starts a sleep");
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .expect("sh printed the sleep's pid")
}
