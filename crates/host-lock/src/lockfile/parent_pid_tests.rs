// codechi:test zut
use super::parent_pid;

#[cfg(unix)]
#[test]
fn reads_the_parent_pid_std_reads() {
    assert_eq!(parent_pid(), std::os::unix::process::parent_id());
}

// A spawned child process: an integration test (rule 11).
#[cfg(windows)]
mod integration {
    use super::parent_pid;

    /// Set in the child: it prints its `parent_pid()` and checks nothing.
    const CHILD: &str = "HOST_LOCK_PARENT_PID_CHILD";

    /// This test binary runs this one test again as a child, which reports `parent_pid()` on a line of its
    /// own. The child's parent is this process, so a wrong snapshot entry (the child's own pid, its
    /// grandparent, or 0 for none found) fails the compare.
    #[test]
    fn zit_a_spawned_child_reads_this_process_as_its_parent() {
        if std::env::var_os(CHILD).is_some() {
            println!("parent_pid={}", parent_pid());
            return;
        }
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "lockfile::parent_pid_tests::integration::zit_a_spawned_child_reads_this_process_as_its_parent",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        // libtest may print the child's test name ahead of its output on the same line.
        let reported = stdout.lines().find_map(|line| line.split_once("parent_pid=").map(|(_, pid)| pid.trim()));
        assert_eq!(reported, Some(std::process::id().to_string().as_str()), "{stdout}");
    }
}
