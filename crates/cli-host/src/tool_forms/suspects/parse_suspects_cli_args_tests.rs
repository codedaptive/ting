// codechi:test zit
use super::{parse_suspects_cli_args::parse_suspects_cli_args, suspects_cli_args::SuspectsCliArgs};

fn parse(args: &[&str]) -> Result<SuspectsCliArgs, String> {
    parse_suspects_cli_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn zut_no_options_are_unset() {
    let args = parse(&[]).unwrap();
    assert_eq!((args.path, args.limit, args.edges, args.json, args.help), (None, None, None, false, false));
}

#[test]
fn zut_long_options_take_separate_values() {
    let args = parse(&["--path", "repo", "--limit", "all", "--edges", "0", "--json"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("all"), Some("0"), true));
}

#[test]
fn zut_short_options_take_separate_values() {
    let args = parse(&["-p", "repo", "-l", "5", "-e", "2"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("5"), Some("2"), false));
}

#[test]
fn zut_long_options_take_equals_values() {
    let args = parse(&["--path=repo", "--limit=5", "--edges=2"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("5"), Some("2"), false));
}

#[test]
fn zut_short_options_take_attached_values() {
    let args = parse(&["-prepo", "-l5", "-e0"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("5"), Some("0"), false));
}

#[test]
fn zut_last_repeated_value_wins() {
    assert_eq!(parse(&["-l1", "--limit=2"]).unwrap().limit.as_deref(), Some("2"));
}

#[test]
fn zut_missing_values_name_the_declaration() {
    assert_eq!(parse(&["-p"]).err().as_deref(), Some("error: option '-p, --path <path>' argument missing"));
    assert_eq!(parse(&["--limit"]).err().as_deref(), Some("error: option '-l, --limit <n|all>' argument missing"));
    assert_eq!(parse(&["--edges"]).err().as_deref(), Some("error: option '-e, --edges <n>' argument missing"));
}

#[test]
fn zut_unknown_options_are_rejected() {
    assert_eq!(parse(&["--bad"]).err().as_deref(), Some("error: unknown option '--bad'"));
    assert_eq!(parse(&["-x"]).err().as_deref(), Some("error: unknown option '-x'"));
}

#[test]
fn zut_positional_arguments_are_counted() {
    assert_eq!(parse(&["a", "b"]).err().as_deref(), Some("error: too many arguments for 'suspects'. Expected 0 arguments but got 2."));
}

#[test]
fn zut_separator_makes_option_looking_token_positional() {
    assert_eq!(parse(&["--", "--json"]).err().as_deref(), Some("error: too many arguments for 'suspects'. Expected 0 arguments but got 1."));
}
