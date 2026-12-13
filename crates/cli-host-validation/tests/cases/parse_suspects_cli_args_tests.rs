use cli_host_validation::{parse_suspects_cli_args, SuspectsCliArgs};

fn parse(args: &[&str]) -> Result<SuspectsCliArgs, String> {
    parse_suspects_cli_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn separate_equals_and_attached_values_keep_the_last_occurrence() {
    let args = parse(&["--path", "repo", "--limit", "all", "--edges", "0", "--json"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("all"), Some("0"), true));
    let args = parse(&["--path=repo", "--limit=5", "--edges=2"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("5"), Some("2"), false));
    let args = parse(&["-prepo", "-l5", "-e0"]).unwrap();
    assert_eq!((args.path.as_deref(), args.limit.as_deref(), args.edges.as_deref(), args.json), (Some("repo"), Some("5"), Some("0"), false));
    assert_eq!(parse(&["-l1", "--limit=2"]).unwrap().limit.as_deref(), Some("2"));
}

#[test]
fn zut_missing_values_name_the_declaration() {
    assert_eq!(parse(&["-p"]).err().as_deref(), Some("error: option '-p, --path <path>' argument missing"));
    assert_eq!(parse(&["--limit"]).err().as_deref(), Some("error: option '-l, --limit <n|all>' argument missing"));
    assert_eq!(parse(&["--edges"]).err().as_deref(), Some("error: option '-e, --edges <n>' argument missing"));
}

#[test]
fn zut_separator_makes_option_looking_token_positional() {
    assert_eq!(parse(&["--", "--json"]).err().as_deref(), Some("error: too many arguments for 'suspects'. Expected 0 arguments but got 1."));
}
