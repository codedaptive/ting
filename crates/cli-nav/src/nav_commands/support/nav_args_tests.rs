// codechi:test rit
//! `NavArgs` as the commands read it: empty by default; options keyed by their long spelling whichever spelling was
//! typed; a boolean present as `"true"`; an option given an empty value present as `""` (the commands then use the
//! fork's `value || default`), and one not given absent; operands in the order typed.

use super::{parse_nav_args, NavArgs};

const DECLARATIONS: &[&str] = &["-p, --path <path>", "-l, --limit <number>", "--symbols-only", "-j, --json"];

fn parse(args: &[&str]) -> NavArgs {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    parse_nav_args("node", &args, DECLARATIONS, 2).unwrap()
}

#[test]
fn the_default_has_no_options_and_no_operands() {
    let args = NavArgs::default();
    assert!(args.options.is_empty() && args.positionals.is_empty());
}

#[test]
fn options_are_keyed_by_their_long_spelling_and_booleans_are_true() {
    let short = parse(&["-p", "/r", "-j"]);
    let long = parse(&["--path", "/r", "--json"]);
    for args in [&short, &long] {
        assert_eq!(args.options.get("--path").map(String::as_str), Some("/r"));
        assert_eq!(args.options.get("--json").map(String::as_str), Some("true"));
        assert!(!args.options.contains_key("-p") && !args.options.contains_key("-j"));
    }
    assert_eq!(parse(&["--symbols-only"]).options.get("--symbols-only").map(String::as_str), Some("true"));
}

#[test]
fn an_empty_value_is_present_and_an_option_not_given_is_absent() {
    let args = parse(&["--limit="]);
    assert_eq!(args.options.get("--limit").map(String::as_str), Some(""));
    assert!(!args.options.contains_key("--path") && !args.options.contains_key("--json"));
}

#[test]
fn operands_keep_their_order_around_options() {
    assert_eq!(parse(&["b", "-j", "a"]).positionals, ["b", "a"]);
}
