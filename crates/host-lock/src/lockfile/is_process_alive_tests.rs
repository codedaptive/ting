// codechi:test zut
// Real processes (this one, init, a spawned child): integration tests (rule 11).
mod integration {
    use super::super::is_process_alive;

    #[cfg(unix)]
    #[test]
    fn this_process_and_init_are_alive_and_a_reaped_child_is_not() {
        assert!(is_process_alive(std::process::id()));
        assert!(is_process_alive(1));
        assert!(!is_process_alive(0));
        assert!(!is_process_alive(u32::MAX));
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert!(!is_process_alive(pid));
    }

    #[cfg(windows)]
    #[test]
    fn this_process_is_alive_and_an_exited_child_is_not() {
        assert!(is_process_alive(std::process::id()));
        assert!(!is_process_alive(0));
        assert!(!is_process_alive(u32::MAX));
        let mut child = std::process::Command::new("cmd").args(["/C", "exit 0"]).spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert!(!is_process_alive(pid));
    }
}
