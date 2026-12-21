// codechi:test zit
use super::{grep_cli_args::GrepCliArgs, parse_grep_args::parse_grep_args};

fn parse(args: &[&str]) -> Result<Option<GrepCliArgs>, String> {
    parse_grep_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn zut_pattern_only_leaves_options_unset() {
    assert_eq!(parse(&["needle"]), Ok(Some(GrepCliArgs { pattern: "needle".into(), ..Default::default() })));
}

#[test]
fn zut_reads_all_options_and_long_equals_values() {
    assert_eq!(parse(&["--in=src", "--path=repo", "--fixed", "--ignore-case", "--strict", "--json", "needle"]),
        Ok(Some(GrepCliArgs { pattern: "needle".into(), in_prefix: Some("src".into()), project_path: Some("repo".into()), fixed: true, ignore_case: true, strict: true, json: true, limit: None })));
}

#[test]
fn zut_limit_requires_a_positive_integer() {
    for (args, expected) in [
        (&["needle"][..], Ok(None)),
        (&["needle", "--limit", "5"], Ok(Some(5))),
        (&["needle", "--limit=5"], Ok(Some(5))),
        (&["needle", "--limit", "0"], Err("--limit must be a positive integer, got \"0\".".into())),
        (&["needle", "--limit", "abc"], Err("--limit must be a positive integer, got \"abc\".".into())),
        (&["needle", "--limit"], Err("--limit needs a number".into())),
    ] {
        assert_eq!(parse(args).map(|parsed| parsed.unwrap().limit), expected, "args {args:?}");
    }
}

#[test]
fn zut_reads_separate_scope_and_short_options() {
    assert_eq!(parse(&["needle", "--in", "src", "-p", "repo", "-i"]),
        Ok(Some(GrepCliArgs { pattern: "needle".into(), in_prefix: Some("src".into()), project_path: Some("repo".into()), ignore_case: true, ..Default::default() })));
}

#[test]
fn zut_long_path_separate_value_is_read() {
    assert_eq!(parse(&["--path", "repo", "needle"]).unwrap().unwrap().project_path.as_deref(), Some("repo"));
}

#[test]
fn zut_separator_treats_later_dash_pattern_as_positional() {
    assert_eq!(parse(&["--fixed", "--", "-dash"]).unwrap().unwrap().pattern, "-dash");
}

#[test]
fn zut_separator_makes_all_remaining_tokens_positional() {
    assert_eq!(parse(&["--", "one", "--json"]), Err("one pattern only (got 2)".into()));
}

#[test]
fn zut_lone_dash_is_a_pattern() {
    assert_eq!(parse(&["-"]).unwrap().unwrap().pattern, "-");
}

#[test]
fn zut_unknown_option_is_an_error() {
    assert_eq!(parse(&["--bogus=one"]), Err("unknown option --bogus=one".into()));
    assert_eq!(parse(&["-x"]), Err("unknown option -x".into()));
}

#[test]
fn zut_missing_scope_is_an_error() {
    assert_eq!(parse(&["needle", "--in"]), Err("--in needs a path".into()));
}

#[test]
fn zut_missing_project_root_names_the_flag() {
    assert_eq!(parse(&["needle", "-p"]), Err("-p needs a project root".into()));
    assert_eq!(parse(&["needle", "--path"]), Err("--path needs a project root".into()));
}

#[test]
fn zut_missing_pattern_is_an_error() {
    assert_eq!(parse(&["--fixed"]), Err("missing <pattern>".into()));
}

#[test]
fn zut_multiple_patterns_are_an_error() {
    assert_eq!(parse(&["one", "two", "three"]), Err("one pattern only (got 3)".into()));
}

#[test]
fn zut_inline_empty_values_are_kept() {
    let parsed = parse(&["needle", "--in=", "--path="]).unwrap().unwrap();
    assert_eq!(parsed.in_prefix.as_deref(), Some(""));
    assert_eq!(parsed.project_path.as_deref(), Some(""));
}

#[test]
fn zut_switch_equals_form_follows_fork() {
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
