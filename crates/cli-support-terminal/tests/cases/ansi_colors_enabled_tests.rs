use cli_support_terminal::ansi_colors_enabled;

fn enabled(args: &[&str], vars: &[(&str, &str)], tty: bool) -> bool {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    ansi_colors_enabled(
        &args,
        &|name| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned()),
        tty,
    )
}

#[test]
fn only_exact_flags_override_the_environment_and_no_color_wins() {
    assert!(!enabled(&["--no-color", "--color"], &[], true));
    assert!(!enabled(&["--color", "--no-color"], &[], true));
    assert!(enabled(&["command", "--color"], &[("NO_COLOR", "1")], false));
    for flag in ["--colors", "--color=always", "--no-color=always"] {
        assert!(!enabled(&[flag], &[], false), "{flag}");
    }
    assert!(enabled(&["--no-color=always"], &[], true));
}

#[test]
fn no_color_then_force_color_take_precedence_over_the_terminal() {
    assert!(!enabled(&[], &[("NO_COLOR", "1"), ("FORCE_COLOR", "1")], true));
    assert!(enabled(&[], &[("NO_COLOR", ""), ("FORCE_COLOR", "1")], false));
    assert!(enabled(&[], &[("FORCE_COLOR", "1")], false));
    for value in ["0", "false", "FALSE", "FaLsE"] {
        assert!(!enabled(&[], &[("FORCE_COLOR", value), ("CI", "1")], true), "{value}");
    }
    assert!(enabled(&[], &[("FORCE_COLOR", "")], true));
    assert!(!enabled(&[], &[("FORCE_COLOR", "")], false));
}

#[test]
fn terminal_and_ci_determine_color_without_overrides() {
    assert!(enabled(&[], &[], true));
    assert!(enabled(&[], &[("TERM", "xterm")], true));
    assert!(!enabled(&[], &[("TERM", "dumb")], true));
    assert!(enabled(&[], &[("TERM", "dumb"), ("CI", "1")], true));
    assert!(enabled(&[], &[("CI", "1")], false));
    assert!(!enabled(&[], &[("CI", "")], false));
    assert!(!enabled(&[], &[], false));
}
