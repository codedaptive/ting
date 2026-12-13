use super::*;

/// Whether `args` parse to a help request: `Ok` with `--help` set to `true`, which the commands answer with their
/// help on stdout and exit 0.
fn asks_help(args: &[&str]) -> bool {
    parse(args).is_ok_and(|p| p.options.get("--help").map(String::as_str) == Some("true"))
}

#[test]
fn help_switches_override_unknown_flags_and_invalid_operand_counts() {
    for args in [vec!["-h"], vec!["--help"], vec!["x", "-h"], vec!["-h", "x"], vec!["x", "-j", "--help"], vec!["-p", "/r", "-h", "x"]] {
        assert!(asks_help(&args), "{args:?}");
    }
    // commander 14 documented behaviour (inferred, not in the fork): `-jh` is `-j` then `-h`.
    assert!(asks_help(&["x", "-jh"]));
    // commander 14 documented behaviour (inferred, not in the fork): help is looked for among the unparsed tokens
    // before unknown options are reported and before the arguments are counted.
    for args in [vec!["-h"], vec!["--bogus", "-h"], vec!["-h", "--bogus"], vec!["a", "b", "-h"], vec!["x", "-xj", "--help"]] {
        assert!(asks_help(&args), "{args:?}");
    }
    // Commander searches for help beyond `--` when an unknown option precedes it.
    assert!(asks_help(&["--bogus", "--", "-h"]));
}

#[test]
fn value_parsing_and_option_boundaries_take_precedence_over_help() {
    // commander 14 documented behaviour (inferred, not in the fork).
    assert_eq!(parsed(&["x", "-l", "-h"]), (opts(&[("--limit", "-h")]), operands(&["x"])));
    assert_eq!(parse(&["x", "--", "-h"]).err(), Some("error: too many arguments for 'callers'. Expected 1 argument but got 2.".to_string()));
    assert_eq!(parse(&["x", "-hj"]).err(), Some("error: unknown option '-hj'".to_string()));
    assert!(!asks_help(&["x", "--help=1"]));
    assert!(!asks_help(&["x", "--helpme"]));
    // commander 14 documented behaviour (inferred, not in the fork): a missing value fails while parsing.
    assert_eq!(parse(&["-h", "-l"]).err(), Some("error: option '-l, --limit <number>' argument missing".to_string()));
}
