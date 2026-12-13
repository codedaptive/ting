use cli_support_terminal::clack_symbols_for;
use cli_support_terminal::ASCII_CLACK;
use cli_support_terminal::UNICODE_CLACK;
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
fn clack_uses_terminal_support_even_when_ting_has_an_override() {
    assert_eq!(
        clack_symbols_for(&env(&[("CCTING_ASCII", "1")]), false),
        UNICODE_CLACK
    );
    assert_eq!(
        clack_symbols_for(
            &env(&[("CCTING_UNICODE", "1"), ("TERM", "linux")]),
            false
        ),
        ASCII_CLACK
    );
    assert_eq!(
        clack_symbols_for(&env(&[("TERM", "linux")]), false),
        ASCII_CLACK
    );
    assert_eq!(clack_symbols_for(&env(&[]), true), ASCII_CLACK);
    assert_eq!(
        clack_symbols_for(&env(&[("WT_SESSION", "abc")]), true),
        UNICODE_CLACK
    );
}
