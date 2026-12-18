// codechi:test zit
use super::taskkill_process;
use std::process::{Command, Stdio};

mod integration {
    use super::*;

    /// `cmd /C pause` waits for a key on its open stdin until it is ended; `taskkill /F` ends a process with
    /// exit code 1.
    #[test]
    fn the_process_is_ended_outright() {
        let mut child = Command::new("cmd")
            .args(["/C", "pause"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        taskkill_process(child.id());
        assert_eq!(child.wait().unwrap().code(), Some(1));
    }
}
