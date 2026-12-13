use cli_index_progress::parse_index_args;

fn parse(command: &str, args: &[&str]) -> cli_index_progress::IndexOptions {
    parse_index_args(command, &args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn each_command_accepts_its_flags_including_short_groups() {
    let init = parse("init", &["-ifvy", "project"]);
    assert!(init.force && init.verbose && init.yes);
    assert_eq!(init.path.as_deref(), Some("project"));
    assert_eq!(parse("init", &["--index"]), parse("init", &[]));
    let index = parse("index", &["project", "--force", "--quiet", "--verbose"]);
    assert!(index.force && index.quiet && index.verbose);
    assert!(parse("uninit", &["-f"]).force);
    assert!(parse("sync", &["-q"]).quiet);
    assert_eq!(parse("sync", &["--", "-path"]).path.as_deref(), Some("-path"));
    assert_eq!(parse("index", &["-fq", "project", "-v"]),
        cli_index_progress::IndexOptions { force: true, quiet: true, verbose: true, path: Some("project".into()), ..cli_index_progress::IndexOptions::default() });
}

#[test]
fn refusals_identify_the_unknown_flag_or_excess_operand_count() {
    for (command, flag) in [("sync", "--force"), ("uninit", "-v"), ("init", "-q"), ("index", "-y")] {
        assert_eq!(parse_index_args(command, &[flag.into()]).unwrap_err(), format!("error: unknown option '{flag}'"));
    }
    assert_eq!(parse_index_args("index", &["one".into(), "two".into()]).unwrap_err(),
        "error: too many arguments for 'index'. Expected 1 argument but got 2.");
    assert_eq!(parse_index_args("index", &["-qx".into()]).unwrap_err(), "error: unknown option '-x'");
    assert_eq!(parse_index_args("index", &["--bogus".into()]).unwrap_err(), "error: unknown option '--bogus'");
    assert_eq!(parse_index_args("sync", &["-i".into()]).unwrap_err(), "error: unknown option '-i'");
}

#[test]
fn empty_dashed_and_escaped_paths_are_positional() {
    assert_eq!(parse("sync", &["-"]).path.as_deref(), Some("-"));
    assert_eq!(parse("index", &[""]).path.as_deref(), Some(""));
    assert_eq!(parse("sync", &[]).path, None);
    assert_eq!(parse("index", &["--", "--force"]), cli_index_progress::IndexOptions { path: Some("--force".into()), ..cli_index_progress::IndexOptions::default() });
    assert_eq!(parse("init", &["--", "-y"]), cli_index_progress::IndexOptions { path: Some("-y".into()), ..cli_index_progress::IndexOptions::default() });
    assert_eq!(parse_index_args("sync", &["--".into(), "--".into(), "x".into()]).unwrap_err(),
        "error: too many arguments for 'sync'. Expected 1 argument but got 2.");
}
