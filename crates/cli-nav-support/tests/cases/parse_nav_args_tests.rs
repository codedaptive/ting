//! Commander's parsing as the fork declares its options (commander ^14, `package.json:46`). The reference archive
//! carries no `node_modules`, so these follow commander's documented `parseOptions` rules: a known flag first; then a
//! single-dash token longer than two is a short flag plus the rest of the token (its value when the flag takes one,
//! otherwise more short flags); `--long=value` only for a flag that takes a value; a token that looks like a negative
//! number is an operand when no option is spelled like one; a missing option value fails at once, an unknown option
//! after parsing, before the operands are counted.

use cli_nav_support::{parse_nav_args, NavArgs};

const GRAPH: &[&str] = &["-p, --path <path>", "-f, --file <path>", "-l, --limit <number>", "-j, --json"];

fn parse(args: &[&str]) -> Result<NavArgs, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    parse_nav_args("callers", &args, GRAPH, 1)
}

/// The options as (long key, value) pairs, sorted, and the operands.
fn parsed(args: &[&str]) -> (Vec<(String, String)>, Vec<String>) {
    let parsed = parse(args).unwrap_or_else(|e| panic!("{args:?}: {e}"));
    let mut options: Vec<(String, String)> = parsed.options.into_iter().collect();
    options.sort();
    (options, parsed.positionals)
}

fn opts(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    list.sort();
    list
}

fn operands(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn refused(args: &[&str]) -> String {
    parse(args).err().unwrap_or_else(|| panic!("{args:?} parsed"))
}

#[test]
fn separate_and_long_forms_set_the_long_key() {
    assert_eq!(
        parsed(&["x", "-p", "/repo", "--file", "a.ts", "-l", "3", "--json"]),
        (opts(&[("--path", "/repo"), ("--file", "a.ts"), ("--limit", "3"), ("--json", "true")]), operands(&["x"]))
    );
    assert_eq!(parsed(&["--limit=7", "x"]), (opts(&[("--limit", "7")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-l", "1", "--limit", "2"]), (opts(&[("--limit", "2")]), operands(&["x"])), "the last wins");
}

#[test]
fn a_value_consumes_the_rest_of_a_short_flag_or_the_next_token() {
    assert_eq!(parsed(&["x", "-l2"]), (opts(&[("--limit", "2")]), operands(&["x"])));
    assert_eq!(parsed(&["-p/some/path", "x"]), (opts(&[("--path", "/some/path")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-l-1"]), (opts(&[("--limit", "-1")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-fa.ts"]), (opts(&[("--file", "a.ts")]), operands(&["x"])));
    // The rest is the value even when it spells a flag.
    assert_eq!(parsed(&["x", "-lj"]), (opts(&[("--limit", "j")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-p="]), (opts(&[("--path", "=")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-l", "-1"]), (opts(&[("--limit", "-1")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-f", "--json"]), (opts(&[("--file", "--json")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-p", "--"]), (opts(&[("--path", "--")]), operands(&["x"])));
}

#[test]
fn combined_flags_are_scanned_until_a_value_or_an_error() {
    assert_eq!(parsed(&["x", "-jl", "2"]), (opts(&[("--json", "true"), ("--limit", "2")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-jl2"]), (opts(&[("--json", "true"), ("--limit", "2")]), operands(&["x"])));
    assert_eq!(parsed(&["-jp/repo", "x"]), (opts(&[("--json", "true"), ("--path", "/repo")]), operands(&["x"])));
    assert_eq!(parsed(&["x", "-jj"]), (opts(&[("--json", "true")]), operands(&["x"])));
    assert_eq!(refused(&["x", "-jl"]), "error: option '-l, --limit <number>' argument missing");
    // `-jx`: -j is known, so the rest `-x` is parsed again and is the unknown option.
    assert_eq!(refused(&["x", "-jx"]), "error: unknown option '-x'");
    // `-xj`: the first letter is unknown, so the whole token is.
    assert_eq!(refused(&["x", "-xj"]), "error: unknown option '-xj'");
    assert_eq!(refused(&["x", "-jjq"]), "error: unknown option '-q'");
}

#[test]
fn a_negative_number_is_an_operand_when_no_option_is_spelled_like_one() {
    assert_eq!(parsed(&["-5"]), (opts(&[]), operands(&["-5"])));
    for number in ["-12", "-1.5", "-.5", "-1e3"] {
        assert_eq!(parsed(&[number]), (opts(&[]), operands(&[number])), "{number}");
    }
    assert_eq!(
        refused(&["x", "-5"]),
        "error: too many arguments for 'callers'. Expected 1 argument but got 2."
    );
    // Not a number: still an unknown option.
    assert_eq!(refused(&["x", "-5a"]), "error: unknown option '-5a'");
}

#[test]
fn missing_values_precede_unknown_flags_then_operand_errors() {
    assert_eq!(refused(&["x", "--bogus", "-l"]), "error: option '-l, --limit <number>' argument missing");
    assert_eq!(refused(&["--a", "--b"]), "error: unknown option '--a'");
    assert_eq!(refused(&["a", "b", "--bogus"]), "error: unknown option '--bogus'");
    assert_eq!(refused(&["--bogus"]), "error: unknown option '--bogus'");
}

#[test]
fn a_lone_dash_is_an_operand_and_a_double_dash_ends_the_options() {
    assert_eq!(parsed(&["-"]), (opts(&[]), operands(&["-"])));
    assert_eq!(parsed(&["-j", "--", "-l"]), (opts(&[("--json", "true")]), operands(&["-l"])));
}

// ---- help: commander's implicit `-h, --help` (the fork declares none of its own) ----

#[path = "help_flags.rs"]
mod help_flags;
