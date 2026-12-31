// codechi:test rit
use super::ansi_colors_enabled;

fn enabled(args: &[&str], vars: &[(&str, &str)], tty: bool) -> bool {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    ansi_colors_enabled(
        &args,
        &|name| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned()),
        tty,
    )
}

#[test]
fn no_color_flag_wins_over_color_in_both_orders() {
    assert!(!enabled(&["--no-color", "--color"], &[], true));
    assert!(!enabled(&["--color", "--no-color"], &[], true));
}

#[test]
fn color_flag_beats_no_color_env_and_pipe() {
    assert!(enabled(&["command", "--color"], &[("NO_COLOR", "1")], false));
}

#[test]
fn only_exact_color_flags_are_recognized() {
    for flag in ["--colors", "--color=always", "--no-color=always"] {
        assert!(!enabled(&[flag], &[], false), "{flag}");
    }
    assert!(enabled(&["--no-color=always"], &[], true));
}

#[test]
fn no_color_env_beats_force_color_and_tty() {
    assert!(!enabled(&[], &[("NO_COLOR", "1"), ("FORCE_COLOR", "1")], true));
}

#[test]
fn empty_no_color_env_is_ignored() {
    assert!(enabled(&[], &[("NO_COLOR", ""), ("FORCE_COLOR", "1")], false));
}

#[test]
fn force_color_enables_a_pipe() {
    assert!(enabled(&[], &[("FORCE_COLOR", "1")], false));
}

#[test]
fn force_color_false_values_disable_even_tty_and_ci() {
    for value in ["0", "false", "FALSE", "FaLsE"] {
        assert!(!enabled(&[], &[("FORCE_COLOR", value), ("CI", "1")], true), "{value}");
    }
}

#[test]
fn empty_force_color_is_ignored() {
    assert!(enabled(&[], &[("FORCE_COLOR", "")], true));
    assert!(!enabled(&[], &[("FORCE_COLOR", "")], false));
}

#[test]
fn tty_enables_color_when_term_is_unset_or_not_dumb() {
    assert!(enabled(&[], &[], true));
    assert!(enabled(&[], &[("TERM", "xterm")], true));
}

#[test]
fn dumb_terminal_does_not_enable_color() {
    assert!(!enabled(&[], &[("TERM", "dumb")], true));
}

#[test]
fn nonempty_ci_enables_color_after_dumb_tty_or_pipe() {
    assert!(enabled(&[], &[("TERM", "dumb"), ("CI", "1")], true));
    assert!(enabled(&[], &[("CI", "1")], false));
}

#[test]
fn empty_ci_is_ignored() {
    assert!(!enabled(&[], &[("CI", "")], false));
}

#[test]
fn pipe_is_plain_by_default() {
    assert!(!enabled(&[], &[], false));
}
