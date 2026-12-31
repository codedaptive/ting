// codechi:test rit
//! `QUERY_OPTIONS` matches the query flags in the fork's `codegraph.ts` at 4fdda779:1495-1498,
//! in commander's flag text; freshness flags are not supported here.

use super::QUERY_OPTIONS;
use crate::nav_commands::support::parse_nav_args;

fn parse(args: &[&str]) -> Result<Vec<(String, String)>, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let mut options: Vec<(String, String)> = parse_nav_args("query", &args, QUERY_OPTIONS, 1)?.options.into_iter().collect();
    options.sort();
    Ok(options)
}

#[test]
fn the_declarations_are_the_forks_in_its_order_and_spelling() {
    assert_eq!(QUERY_OPTIONS, ["-p, --path <path>", "-l, --limit <number>", "-k, --kind <kind>", "-j, --json"]);
}

#[test]
fn the_fresh_and_checkpoint_flags_are_not_declared() {
    assert!(QUERY_OPTIONS.iter().all(|d| !d.contains("--fresh") && !d.contains("--checkpoint")));
    assert_eq!(parse(&["q", "--checkpoint"]), Err("error: unknown option '--checkpoint'".to_string()));
}

#[test]
fn path_limit_and_kind_take_a_value_and_json_does_not() {
    assert_eq!(
        parse(&["q", "-p", "/r", "-l", "3", "-k", "class", "-j"]),
        Ok(vec![
            ("--json".to_string(), "true".to_string()),
            ("--kind".to_string(), "class".to_string()),
            ("--limit".to_string(), "3".to_string()),
            ("--path".to_string(), "/r".to_string()),
        ])
    );
    for (flag, declaration) in [("-p", "-p, --path <path>"), ("-l", "-l, --limit <number>"), ("-k", "-k, --kind <kind>")] {
        assert_eq!(parse(&["q", flag]), Err(format!("error: option '{declaration}' argument missing")), "{flag}");
    }
    // A boolean takes no `=value`: the token is then not a known option.
    assert!(parse(&["q", "--json=1"]).is_err());
}
