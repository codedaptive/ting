mod integration {
    use cli_host_harness::{choose_harnesses, Harness, parse_install_args};
    use cli_host_harness::InstallEnv;
    use shared::test_support::TempDir;

    fn ids(harnesses: Vec<Harness>) -> Vec<&'static str> { harnesses.into_iter().map(Harness::id).collect() }

    #[test]
    fn zit_targets_filter_to_detected_and_the_picker_runs_only_on_a_terminal() {
        let t = TempDir::new("choose-harnesses");
        for dir in [".codex", ".cursor"] { std::fs::create_dir_all(t.join("home").join(dir)).unwrap(); }
        let mut env = InstallEnv::from_process(&|key| (key == "HOME").then(|| t.join("home").display().to_string()), Some(t.join("exe")), Some(t.join("home")), false, Box::new(cli_install_fake::FakeInstallSystem::new())).unwrap();
        let opts = |args: &[&str]| parse_install_args(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).ok().unwrap();
        let mut out = Vec::new();
        assert_eq!(ids(choose_harnesses(&env, &opts(&["--target", "claude,cursor"]), &mut "".as_bytes(), &mut out)), ["cursor"]);
        assert!(String::from_utf8(std::mem::take(&mut out)).unwrap().contains("skipped claude: not detected"));
        assert_eq!(ids(choose_harnesses(&env, &opts(&[]), &mut "1\n\n".as_bytes(), &mut out)), ["codex", "cursor"]);
        env.interactive = true;
        assert_eq!(ids(choose_harnesses(&env, &opts(&["-y"]), &mut "1\n\n".as_bytes(), &mut out)), ["codex", "cursor"]);
        assert_eq!(ids(choose_harnesses(&env, &opts(&[]), &mut "1\n\n".as_bytes(), &mut out)), ["cursor"]);
    }
}
