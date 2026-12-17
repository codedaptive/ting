// codechi:test rit
mod integration {
    use super::super::{choose_harnesses::choose_harnesses, harness::Harness, parse_install_args::parse_install_args, test_support::test_env};
    use shared::test_support::TempDir;

    fn ids(harnesses: Vec<Harness>) -> Vec<&'static str> { harnesses.into_iter().map(Harness::id).collect() }

    #[test]
    fn zit_targets_filter_to_detected_and_the_picker_runs_only_on_a_terminal() {
        let t = TempDir::new("choose-harnesses");
        for dir in [".codex", ".cursor"] { std::fs::create_dir_all(t.join("home").join(dir)).unwrap(); }
        let mut env = test_env(t.join("home"), t.join("home"), t.join("exe"));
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
