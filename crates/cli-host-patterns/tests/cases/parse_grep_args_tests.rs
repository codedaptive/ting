use cli_host_patterns::{GrepCliArgs, parse_grep_args};

fn parse(args: &[&str]) -> Result<Option<GrepCliArgs>, String> {
    parse_grep_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn zut_reads_all_options_and_long_equals_values() {
    assert_eq!(parse(&["--in=src", "--path=repo", "--fixed", "--ignore-case", "--strict", "--json", "needle"]),
        Ok(Some(GrepCliArgs { pattern: "needle".into(), in_prefix: Some("src".into()), project_path: Some("repo".into()), fixed: true, ignore_case: true, strict: true, json: true })));
}

#[test]
fn only_one_pattern_is_accepted_including_after_the_separator() {
    assert_eq!(parse(&["--", "one", "--json"]), Err("one pattern only (got 2)".into()));
    assert_eq!(parse(&["-"]).unwrap().unwrap().pattern, "-");
    assert_eq!(parse(&["--fixed"]), Err("missing <pattern>".into()));
    assert_eq!(parse(&["one", "two", "three"]), Err("one pattern only (got 3)".into()));
}

#[test]
fn invalid_options_and_missing_values_name_the_flag() {
    assert_eq!(parse(&["--bogus=one"]), Err("unknown option --bogus=one".into()));
    assert_eq!(parse(&["-x"]), Err("unknown option -x".into()));
    assert_eq!(parse(&["needle", "--in"]), Err("--in needs a path".into()));
    assert_eq!(parse(&["needle", "-p"]), Err("-p needs a project root".into()));
    assert_eq!(parse(&["needle", "--path"]), Err("--path needs a project root".into()));
}

#[test]
fn inline_values_are_kept_for_paths_and_ignored_for_switches() {
    let parsed = parse(&["needle", "--in=", "--path="]).unwrap().unwrap();
    assert_eq!(parsed.in_prefix.as_deref(), Some(""));
    assert_eq!(parsed.project_path.as_deref(), Some(""));
    let parsed = parse(&["needle", "--fixed=no", "--json=no"]).unwrap().unwrap();
    assert!(parsed.fixed);
    assert!(parsed.json);
}

#[test]
fn zut_help_and_option_precedence() {
    for (args, expected) in [
        (&["-h"][..], Ok(None)),
        (&["--help=no"], Err("unknown option --help=no".into())),
        (&["--", "-h"], Ok(Some(GrepCliArgs { pattern: "-h".into(), ..Default::default() }))),
        (&["--bogus", "x"], Err("unknown option --bogus".into())),
        (&["--bogus", "-x"], Err("unknown option --bogus".into())),
    ] {
        assert_eq!(parse(args), expected, "args {args:?}");
    }
}
