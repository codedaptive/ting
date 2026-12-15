//! `run_project` hands its arguments to cli-host's `project_command`, run here against the real cli-host crate.

mod integration {
    use cli_routes::run_project;
    use ::cli_support_server::ServeEnv;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn help_and_bad_options_are_resolved_before_state_lookup() {
        assert_eq!(run_project(&args(&["--help"]), &ServeEnv::default()), 0);
        assert_eq!(run_project(&args(&["--bogus"]), &ServeEnv::default()), 1);
    }

}
