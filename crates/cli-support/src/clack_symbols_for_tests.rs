// codechi:test zit
use super::clack_symbols_for;
use super::ASCII_CLACK;
use super::UNICODE_CLACK;
use std::collections::HashMap;

/// An environment holding exactly `vars`.
fn env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: HashMap<String, String> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |name| vars.get(name).cloned()
}

#[test]
fn ccting_ascii_does_not_turn_clack_ascii() {
    assert_eq!(
        clack_symbols_for(&env(&[("CCTING_ASCII", "1")]), false),
        UNICODE_CLACK
    );
}

#[test]
fn ccting_unicode_does_not_turn_clack_unicode_on_the_linux_console() {
    assert_eq!(
        clack_symbols_for(
            &env(&[("CCTING_UNICODE", "1"), ("TERM", "linux")]),
            false
        ),
        ASCII_CLACK
    );
}

#[test]
fn the_linux_console_is_ascii() {
    assert_eq!(
        clack_symbols_for(&env(&[("TERM", "linux")]), false),
        ASCII_CLACK
    );
}

#[test]
fn an_empty_environment_off_windows_is_unicode() {
    assert_eq!(clack_symbols_for(&env(&[]), false), UNICODE_CLACK);
}

#[test]
fn windows_with_nothing_set_is_ascii() {
    assert_eq!(clack_symbols_for(&env(&[]), true), ASCII_CLACK);
}

#[test]
fn windows_terminal_is_unicode() {
    assert_eq!(
        clack_symbols_for(&env(&[("WT_SESSION", "abc")]), true),
        UNICODE_CLACK
    );
}
