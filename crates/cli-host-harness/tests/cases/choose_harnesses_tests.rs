mod integration {
    use cli_host_harness::{choose_harnesses, Harness, parse_install_args};
    use cli_host_harness::InstallEnv;
    use shared::test_support::TempDir;

    fn ids(harnesses: Vec<Harness>) -> Vec<&'static str> { harnesses.into_iter().map(Harness::id).collect() }

    #[test]
    fn zit_targets_filter_to_detected_and_the_picker_runs_only_on_a_terminal() {
        let t = TempDir::new("choose-harnesses");
        for dir in [".codex", ".grok"] { std::fs::create_dir_all(t.join("home").join(dir)).unwrap(); }
        let mut env = InstallEnv::from_process(&|key| (key == "HOME").then(|| t.join("home").display().to_string()), Some(t.join("exe")), Some(t.join("home")), false, Box::new(cli_install_fake::FakeInstallSystem::new())).unwrap();
        let opts = |args: &[&str]| parse_install_args(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).ok().unwrap();
        let mut out = Vec::new();
        assert_eq!(ids(choose_harnesses(&env, &opts(&["--target", "claude,grok"]), &mut "".as_bytes(), &mut out)), ["grok"]);
        assert!(String::from_utf8(std::mem::take(&mut out)).unwrap().contains("skipped claude: not detected"));
        assert_eq!(ids(choose_harnesses(&env, &opts(&[]), &mut "1\n\n".as_bytes(), &mut out)), ["codex", "grok"]);
        env.interactive = true;
        assert_eq!(ids(choose_harnesses(&env, &opts(&["-y"]), &mut "1\n\n".as_bytes(), &mut out)), ["codex", "grok"]);
        assert_eq!(ids(choose_harnesses(&env, &opts(&[]), &mut "1\n\n".as_bytes(), &mut out)), ["grok"]);
    }
}

#[test]
fn grok_detection_distinguishes_the_folder_from_the_command() {
    use cli_host_harness::{choose_harnesses, parse_install_args, Harness};
    let tmp = shared::test_support::TempDir::new("grok-path");
    let mut env = cli_install_fake::test_env(tmp.join("home"), tmp.join("cwd"), tmp.join("exe"));
    let opts = parse_install_args(&["-y".into()]).unwrap();
    let detected = |env: &cli_host_harness::InstallEnv| choose_harnesses(env, &opts, &mut &b""[..], &mut Vec::new());
    std::fs::create_dir_all(env.home.join(".cursor")).unwrap();
    std::fs::write(env.home.join(".grok"), "").unwrap();
    assert!(detected(&env).is_empty());
    assert!(!env.grok_on_path());
    env.path = Some(env.home.display().to_string());
    let exe = env.home.join(format!("grok{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&exe, "").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert!(!env.grok_on_path());
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(env.grok_on_path());
    assert_eq!(detected(&env), [Harness::Grok]);
    std::fs::remove_file(env.home.join(".grok")).unwrap();
    std::fs::create_dir(env.home.join(".grok")).unwrap();
    assert_eq!(detected(&env), [Harness::Grok]);
    std::fs::remove_file(exe).unwrap();
    assert!(!env.grok_on_path());
    assert_eq!(detected(&env), [Harness::Grok]);
}
