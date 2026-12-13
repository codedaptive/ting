mod integration {
    use cli_host_harness::{InstallEnv, InstallSystem};
    fn system() -> Box<dyn InstallSystem> {
        InstallEnv::from_process(&|_| Some("/home/test".into()), Some("ccting".into()), Some(".".into()), false).unwrap().system
    }
    use shared::test_support::TempDir;

    #[test]
    fn zit_run_gives_stdout_or_names_the_failed_command() {
        // (program, args, expected)
        let rows: [(&str, &[&str], Result<&str, &str>); 2] = [("echo", &["hi"], Ok("hi\n")), ("false", &[], Err("false"))];
        for (program, args, expected) in rows {
            let got = system().run(program, args);
            match expected {
                Ok(stdout) => assert_eq!(got, Ok(stdout.to_owned()), "{program}"),
                Err(named) => assert!(got.as_ref().is_err_and(|why| why.starts_with(named)), "{program}: {got:?}"),
            }
        }
    }

    #[test]
    fn zit_stop_server_finds_no_server_in_an_empty_state_dir() {
        let t = TempDir::new("process-install-system");
        let state = t.join("state");
        std::fs::create_dir_all(&state).unwrap();
        assert_eq!(system().stop_server(&state), Ok(None));
    }
}
