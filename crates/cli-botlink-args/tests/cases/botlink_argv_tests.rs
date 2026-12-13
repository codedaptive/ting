use cli_botlink_args::botlink_argv;
use ::shared::PROGRAM_NAME;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_botlink_executable_adds_the_command_exactly_once() {
    for argv0 in [
        format!("{PROGRAM_NAME}-botLink"),
        format!("/x/bin/{PROGRAM_NAME}-botLink"),
        format!("./{PROGRAM_NAME}-botLink"),
    ] {
        assert_eq!(
            botlink_argv(Some(&argv0), args(&["ping"])),
            args(&["botlink", "ping"])
        );
    }
    assert_eq!(
        botlink_argv(Some(&format!("{PROGRAM_NAME}-botLink")), args(&[])),
        args(&["botlink"])
    );
    assert_eq!(
        botlink_argv(Some(&format!("{PROGRAM_NAME}-botLink")), args(&["botlink", "list"])),
        args(&["botlink", "list"])
    );
}

#[test]
fn any_other_name_leaves_the_arguments_alone() {
    for argv0 in [
        Some(PROGRAM_NAME.to_string()),
        Some(format!("/x/{PROGRAM_NAME}-botlink")),
        Some(format!("{PROGRAM_NAME}-botLink-old")),
        None,
    ] {
        assert_eq!(
            botlink_argv(argv0.as_deref(), args(&["serve", "--mcp"])),
            args(&["serve", "--mcp"])
        );
    }
}
