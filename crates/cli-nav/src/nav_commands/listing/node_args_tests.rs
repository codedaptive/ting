// codechi:test zit
//! The fork's `node` arguments for `node` (`codegraph.ts:1787-1806`): `--file` is file mode, and a name
//! beside it other than the file pins a symbol with its body; else a name holding `/` or `\` is a file read (back
//! slashes made forward) and any other name a symbol with its body; a set `--limit` passes
//! `parseInt`'s positive result; `--offset` is passed separately and `--symbols-only` passes `symbolsOnly`.

use super::node_args::{node_args, node_offset};
use crate::nav_commands::support::NavArgs;

fn args(name: Option<&str>, options: &[(&str, &str)]) -> String {
    let parsed = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: name.into_iter().map(String::from).collect(),
    };
    serde_json::to_string(&node_args(&parsed)).unwrap()
}

#[test]
fn a_bare_name_is_a_symbol_with_its_body() {
    assert_eq!(args(Some("parseToken"), &[]), r#"{"symbol":"parseToken","includeCode":true}"#);
    assert_eq!(args(Some("Left.run"), &[]), r#"{"symbol":"Left.run","includeCode":true}"#);
}

#[test]
fn a_name_with_a_separator_is_a_file_read_with_forward_slashes() {
    assert_eq!(args(Some("src/auth.ts"), &[]), r#"{"file":"src/auth.ts"}"#);
    assert_eq!(args(Some("src\\auth\\session.ts"), &[]), r#"{"file":"src/auth/session.ts"}"#);
}

#[test]
fn the_file_option_is_file_mode_and_another_name_pins_a_symbol_in_it() {
    assert_eq!(args(None, &[("--file", "a.ts")]), r#"{"file":"a.ts"}"#);
    assert_eq!(args(Some("a.ts"), &[("--file", "a.ts")]), r#"{"file":"a.ts"}"#);
    assert_eq!(
        args(Some("util"), &[("--file", "src\\a.ts")]),
        r#"{"file":"src\\a.ts","symbol":"util","includeCode":true}"#,
        "the option is passed as given"
    );
}

#[test]
fn empty_values_are_unset() {
    assert_eq!(args(Some(""), &[]), "{}");
    assert_eq!(args(Some("util"), &[("--file", "")]), r#"{"symbol":"util","includeCode":true}"#);
    assert_eq!(args(Some("a.ts"), &[("--offset", ""), ("--limit", "")]), r#"{"symbol":"a.ts","includeCode":true}"#);
}

#[test]
fn limit_and_symbols_only_are_handler_arguments_but_offset_is_separate() {
    let parsed = NavArgs {
        options: [("--symbols-only", "true"), ("--limit", "20"), ("--offset", "5x")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        positionals: vec!["src/a.ts".into()],
    };
    let handler = node_args(&parsed);
    assert_eq!(handler.keys().map(String::as_str).collect::<Vec<_>>(), ["file", "limit", "symbolsOnly"]);
    assert_eq!(handler["limit"].as_f64(), Some(20.0));
    assert_eq!(node_offset(&parsed), Some(5.0));
    assert_eq!((&handler["file"], &handler["symbolsOnly"]), (&serde_json::json!("src/a.ts"), &serde_json::json!(true)));
}

#[test]
fn node_offset_parses_present_values_and_preserves_special_numbers() {
    let mut parsed = NavArgs::default();
    assert_eq!(node_offset(&parsed), None);
    parsed.options.insert("--offset".into(), "".into());
    assert_eq!(node_offset(&parsed), None);
    for (value, expected) in [("2", 2.0), ("2abc", 2.0), ("0", 0.0), ("-3", -3.0)] {
        parsed.options.insert("--offset".into(), value.into());
        assert_eq!(node_offset(&parsed), Some(expected));
    }
    parsed.options.insert("--offset".into(), "abc".into());
    assert!(node_offset(&parsed).unwrap().is_nan());
    parsed.options.insert("--offset".into(), "9".repeat(400));
    assert_eq!(node_offset(&parsed), Some(f64::INFINITY));
}
