// codechi:test zut
use super::resolve_workers_from_env::resolve_workers_from_env;

#[test]
fn zut_from_env_missing_or_without_digits_selects_automatic_workers() {
    // U+0085 is Unicode White_Space but not JS whitespace, so `parseInt` finds no digits.
    for value in [None, Some(""), Some("x"), Some("-"), Some("  "), Some("+x"), Some("\u{85}3")] {
        let env = |name: &str| {
            if name == "CCTING_RESOLVE_WORKERS" {
                value.map(str::to_owned)
            } else {
                None
            }
        };
        assert_eq!(resolve_workers_from_env(&env), None, "value: {value:?}");
    }
}

#[test]
fn zut_from_env_parses_decimal_prefix_with_whitespace_sign_and_trailing_text() {
    for (value, expected) in [
        ("3", Some(3)),
        ("3x", Some(3)),
        ("2.9", Some(2)),
        ("  +3tail", Some(3)),
        ("\t\n3", Some(3)),
        ("\u{00a0}\u{feff}3", Some(3)),
        ("0x10", Some(0)),
    ] {
        let env = |name: &str| (name == "CCTING_RESOLVE_WORKERS").then(|| value.to_owned());
        assert_eq!(resolve_workers_from_env(&env), expected, "value: {value:?}");
    }
}

#[test]
fn zut_from_env_nonpositive_workers_select_sequential_resolution() {
    for value in ["0", "-1", "-0", "  -12suffix"] {
        let env = |name: &str| (name == "CCTING_RESOLVE_WORKERS").then(|| value.to_owned());
        assert_eq!(resolve_workers_from_env(&env), Some(0), "value: {value:?}");
    }
}

#[test]
fn zut_from_env_clamps_positive_workers_to_sixteen() {
    for (value, expected) in [("16", Some(16)), ("17", Some(16)), ("40", Some(16))] {
        let env = |name: &str| (name == "CCTING_RESOLVE_WORKERS").then(|| value.to_owned());
        assert_eq!(resolve_workers_from_env(&env), expected, "value: {value:?}");
    }
}

#[test]
fn zut_from_env_saturates_overflow_by_sign() {
    for (value, expected) in [
        ("999999999999999999999999999999", Some(16)),
        ("-999999999999999999999999999999", Some(0)),
    ] {
        let env = |name: &str| (name == "CCTING_RESOLVE_WORKERS").then(|| value.to_owned());
        assert_eq!(resolve_workers_from_env(&env), expected, "value: {value:?}");
    }
}
