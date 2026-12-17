// codechi:test zut
//! `run_project` hands its arguments to cli-host's `project_command`, run here against the real cli-host crate.

mod integration {
    use super::super::run_project::run_project;
    use ::cli_support::ServeEnv;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn rit_help_exits_0_before_any_state_dir_is_read() {
        assert_eq!(run_project(&args(&["--help"]), &ServeEnv::default()), 0);
    }

    #[test]
    fn rit_an_unknown_option_exits_1_before_any_state_dir_is_read() {
        assert_eq!(run_project(&args(&["--bogus"]), &ServeEnv::default()), 1);
    }
}
