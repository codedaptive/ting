use super::install_env::InstallEnv;
use std::path::PathBuf;

fn fake(vars: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
}

fn build(
    vars: &'static [(&'static str, &'static str)],
    home: Option<&str>,
    exe: Option<&str>,
    cwd: Option<&str>,
    interactive: bool,
) -> Result<InstallEnv, String> {
    InstallEnv::from_process(
        &fake(vars),
        home.map(PathBuf::from),
        exe.map(PathBuf::from),
        cwd.map(PathBuf::from),
        interactive,
    )
}

#[test]
fn zut_takes_each_field_from_what_it_is_given() {
    let vars = &[
        ("PATH", "/a:/b"),
        ("XDG_STATE_HOME", "/state"),
        ("CCTING_STATE_DIR", "/ccting-state"),
        ("XDG_CONFIG_HOME", "/config"),
    ];
    let env = build(vars, Some("/home/u"), Some("/bin/ccting"), Some("/work"), true).unwrap();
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
fn zut_unset_variables_stay_none_and_not_interactive_is_kept() {
    let env = build(&[], Some("/home/u"), Some("/bin/ccting"), Some("/work"), false).unwrap();
    assert_eq!(env.path, None);
    assert_eq!(env.xdg_state_home, None);
    assert_eq!(env.state_dir_var, None);
    assert_eq!(env.xdg_config_home, None);
    assert!(!env.interactive);
}

#[test]
fn zut_no_home_is_an_error() {
    for vars in [&[][..], &[("HOME", "/raw")]] {
        let err = build(vars, None, Some("/bin/ccting"), Some("/work"), false).err();
        assert_eq!(err.as_deref(), Some("cannot find the home directory"), "{vars:?}");
    }
}

#[test]
fn zut_missing_executable_is_an_error() {
    let err = build(&[], Some("/home/u"), None, Some("/work"), false).err();
    assert_eq!(err.as_deref(), Some("cannot find the running executable"));
}

#[test]
fn zut_missing_working_directory_is_an_error() {
    let err = build(&[], Some("/home/u"), Some("/bin/ccting"), None, false).err();
    assert_eq!(err.as_deref(), Some("cannot read the working directory"));
}
