use server_host_hook::hook::clear_git_environment;
use std::ffi::OsString;

fn cleared(names: &[&str]) -> Vec<String> {
    let mut removed = Vec::new();
    clear_git_environment(names.iter().map(OsString::from), |name| {
        removed.push(name.to_string_lossy().into_owned())
    });
    removed
}

#[test]
fn removes_every_git_variable_but_the_exec_path() {
    assert_eq!(
        cleared(&[
            "GIT_DIR",
            "PATH",
            "GIT_EXEC_PATH",
            "GIT_CEILING_DIRECTORIES",
            "git_config_count",
            "HOME",
            "GIT_FUTURE_THING",
        ]),
        ["GIT_DIR", "GIT_CEILING_DIRECTORIES", "git_config_count", "GIT_FUTURE_THING"]
    );
}
