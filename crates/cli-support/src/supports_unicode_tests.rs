// codechi:test rit
use super::supports_unicode;

/// An environment holding exactly `vars`.
fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: Vec<(String, String)> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

#[test]
fn unicode_off_windows_except_on_the_linux_console() {
    assert!(supports_unicode(&env(&[]), false));
    assert!(supports_unicode(&env(&[("TERM", "xterm-256color")]), false));
    assert!(!supports_unicode(&env(&[("TERM", "linux")]), false));
}

#[test]
fn the_escape_hatches_win_and_ascii_beats_unicode() {
    assert!(!supports_unicode(&env(&[("CCTING_ASCII", "1")]), false));
    assert!(supports_unicode(
        &env(&[("CCTING_UNICODE", "1"), ("TERM", "linux")]),
        false
    ));
    assert!(supports_unicode(&env(&[("CCTING_UNICODE", "1")]), true));
    assert!(!supports_unicode(
        &env(&[("CCTING_ASCII", "1"), ("CCTING_UNICODE", "1")]),
        false
    ));
    assert!(!supports_unicode(
        &env(&[("CCTING_ASCII", "1"), ("WT_SESSION", "x")]),
        true
    ));
    assert!(supports_unicode(&env(&[("CCTING_ASCII", "0")]), false));
}

#[test]
fn windows_is_ascii_unless_a_known_terminal_says_otherwise() {
    assert!(!supports_unicode(&env(&[]), true));
    assert!(!supports_unicode(&env(&[("CI", "")]), true));
    for vars in [
        [("CI", "true")],
        [("WT_SESSION", "abc")],
        [("TERMINUS_SUBLIME", "1")],
        [("ConEmuTask", "{cmd::Cmder}")],
        [("TERM_PROGRAM", "Terminus-Sublime")],
        [("TERM_PROGRAM", "vscode")],
        [("TERM", "xterm-256color")],
        [("TERM", "alacritty")],
        [("TERMINAL_EMULATOR", "JetBrains-JediTerm")],
    ] {
        assert!(supports_unicode(&env(&vars), true), "{vars:?}");
    }
    assert!(!supports_unicode(&env(&[("TERM", "xterm")]), true));
}
