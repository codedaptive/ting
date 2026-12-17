// codechi:test zit
use super::{query_limit, QUERY_OPTIONS};
use crate::nav_commands::support::parse_nav_args;
use crate::nav_commands::support::NavArgs;

fn parse(args: &[&str]) -> Result<NavArgs, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    parse_nav_args("query", &args, QUERY_OPTIONS, 1)
}

fn limit(args: &[&str]) -> f64 {
    query_limit(&parse(args).unwrap())
}

#[test]
fn query_takes_path_limit_kind_and_json() {
    let parsed = parse(&["auth", "-p", "/repo", "-l", "3", "-k", "function", "-j"]).unwrap();
    assert_eq!(parsed.positionals, vec!["auth".to_string()]);
    for (key, value) in [("--path", "/repo"), ("--limit", "3"), ("--kind", "function"), ("--json", "true")] {
        assert_eq!(parsed.options.get(key).map(String::as_str), Some(value), "{key}");
    }
    let long = parse(&["--path=/repo", "--limit", "4", "--kind", "class", "--json", "auth"]).unwrap();
    assert_eq!(long.options.get("--kind").map(String::as_str), Some("class"));
}

#[test]
fn query_refuses_what_it_does_not_declare_as_commander_does() {
    assert_eq!(parse(&["auth", "--fresh"]).err(), Some("error: unknown option '--fresh'".to_string()));
    assert_eq!(parse(&["auth", "-f", "a.ts"]).err(), Some("error: unknown option '-f'".to_string()));
    assert_eq!(parse(&["auth", "-l"]).err(), Some("error: option '-l, --limit <number>' argument missing".to_string()));
    assert_eq!(parse(&["auth", "-k"]).err(), Some("error: option '-k, --kind <kind>' argument missing".to_string()));
    assert_eq!(
        parse(&["a", "b"]).err(),
        Some("error: too many arguments for 'query'. Expected 1 argument but got 2.".to_string())
    );
}

#[test]
fn the_limit_is_parse_int_of_the_option_or_ten() {
    assert_eq!(limit(&["auth"]), 10.0);
    assert_eq!(limit(&["auth", "--limit="]), 10.0);
    for (text, expected) in [("1", 1.0), ("25", 25.0), ("0", 0.0), ("-1", -1.0), ("3.9", 3.0), ("7x", 7.0)] {
        assert_eq!(limit(&["auth", "-l", text]), expected, "{text}");
    }
    assert!(limit(&["auth", "-l", "abc"]).is_nan());
    let huge = format!("1{}", "0".repeat(400));
    assert_eq!(limit(&["auth", "-l", huge.as_str()]), f64::INFINITY);
}
