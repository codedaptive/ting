use cli_host_harness::InstallEnv;
use std::path::PathBuf;

fn fake(vars: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
}

fn build(vars: &'static [(&'static str, &'static str)], exe: Option<&str>, cwd: Option<&str>, interactive: bool) -> Result<InstallEnv, String> {
    InstallEnv::from_process(&fake(vars), exe.map(PathBuf::from), cwd.map(PathBuf::from), interactive, Box::new(cli_install_fake::FakeInstallSystem::new()))
}

#[test]
fn zut_takes_each_field_from_what_it_is_given() {
    let vars = &[
        ("HOME", "/home/u"),
        ("PATH", "/a:/b"),
        ("XDG_STATE_HOME", "/state"),
        ("CCTING_STATE_DIR", "/ccting-state"),
        ("XDG_CONFIG_HOME", "/config"),
    ];
    let env = build(vars, Some("/bin/ccting"), Some("/work"), true).unwrap();
    assert_eq!(env.home, PathBuf::from("/home/u"));
    assert_eq!(env.path.as_deref(), Some("/a:/b"));
    assert_eq!(env.xdg_state_home.as_deref(), Some("/state"));
    assert_eq!(env.state_dir_var.as_deref(), Some("/ccting-state"));
    assert_eq!(env.xdg_config_home.as_deref(), Some("/config"));
    assert_eq!(env.current_exe, PathBuf::from("/bin/ccting"));
    assert_eq!(env.cwd, PathBuf::from("/work"));
    assert!(env.interactive);
}

#[test]
fn an_incomplete_process_environment_names_the_missing_input() {
    assert_eq!(build(&[], Some("/bin/ccting"), Some("/work"), false).err().as_deref(), Some("HOME is not set"));
    assert_eq!(build(&[("HOME", "")], Some("/bin/ccting"), Some("/work"), false).err().as_deref(), Some("HOME is not set"));
    let err = build(&[("HOME", "/home/u")], None, Some("/work"), false).err();
    assert_eq!(err.as_deref(), Some("cannot find the running executable"));
    let err = build(&[("HOME", "/home/u")], Some("/bin/ccting"), None, false).err();
    assert_eq!(err.as_deref(), Some("cannot read the working directory"));
}
