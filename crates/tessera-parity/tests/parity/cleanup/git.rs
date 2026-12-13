//! Runs git in a folder and returns what it printed; a failing git fails the test.
//!
//! Every call runs git with `-c maintenance.auto=false -c gc.auto=0`, so no git it runs starts automatic
//! maintenance or garbage collection. Without them a `git commit` can leave a detached auto-maintenance run
//! behind that still holds `objects/maintenance.lock` after the commit returns, and a later local clone that
//! copies the objects folder fails when that lock file vanishes under it.
use std::path::Path;
use std::process::Command;

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}
