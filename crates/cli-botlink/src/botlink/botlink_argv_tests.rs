// codechi:test zut
use super::botlink_argv;
use ::shared::PROGRAM_NAME;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_botlink_name_runs_the_botlink_command() {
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
}

#[test]
fn an_explicit_botlink_is_not_doubled() {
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
