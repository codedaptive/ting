// codechi:test zit
use super::parse_index_args;

fn parse(command: &str, args: &[&str]) -> super::IndexOptions {
    parse_index_args(command, &args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn command_specific_flags_and_legacy_index_parse_in_any_order() {
    let init = parse("init", &["-ifvy", "project"]);
    assert!(init.force && init.verbose && init.yes);
    assert_eq!(init.path.as_deref(), Some("project"));
    assert_eq!(parse("init", &["--index"]), parse("init", &[]));
    let index = parse("index", &["project", "--force", "--quiet", "--verbose"]);
    assert!(index.force && index.quiet && index.verbose);
    assert!(parse("uninit", &["-f"]).force);
    assert!(parse("sync", &["-q"]).quiet);
    assert_eq!(parse("sync", &["--", "-path"]).path.as_deref(), Some("-path"));
}

#[test]
fn rejects_foreign_flags_and_excess_arguments_with_commander_text() {
    for (command, flag) in [("sync", "--force"), ("uninit", "-v"), ("init", "-q"), ("index", "-y")] {
        assert_eq!(parse_index_args(command, &[flag.into()]).unwrap_err(), format!("error: unknown option '{flag}'"));
    }
    assert_eq!(parse_index_args("index", &["one".into(), "two".into()]).unwrap_err(),
        "error: too many arguments for 'index'. Expected 1 argument but got 2.");
}

#[test]
fn grouped_short_flags_and_the_path_mix_in_any_position() {
    assert_eq!(parse("index", &["-fq", "project", "-v"]),
        super::IndexOptions { force: true, quiet: true, verbose: true, path: Some("project".into()), ..super::IndexOptions::default() });
}

#[test]
fn a_lone_dash_or_an_empty_argument_is_a_positional_path() {
    assert_eq!(parse("sync", &["-"]).path.as_deref(), Some("-"));
    assert_eq!(parse("index", &[""]).path.as_deref(), Some(""));
    assert_eq!(parse("sync", &[]).path, None);
}

#[test]
fn everything_after_the_end_marker_is_positional_even_when_it_looks_like_a_flag() {
    assert_eq!(parse("index", &["--", "--force"]), super::IndexOptions { path: Some("--force".into()), ..super::IndexOptions::default() });
    assert_eq!(parse("init", &["--", "-y"]), super::IndexOptions { path: Some("-y".into()), ..super::IndexOptions::default() });
    assert_eq!(parse_index_args("sync", &["--".into(), "--".into(), "x".into()]).unwrap_err(),
        "error: too many arguments for 'sync'. Expected 1 argument but got 2.");
}

#[test]
fn an_unknown_flag_inside_a_group_is_reported_as_the_one_flag() {
    assert_eq!(parse_index_args("index", &["-qx".into()]).unwrap_err(), "error: unknown option '-x'");
    assert_eq!(parse_index_args("index", &["--bogus".into()]).unwrap_err(), "error: unknown option '--bogus'");
    assert_eq!(parse_index_args("sync", &["-i".into()]).unwrap_err(), "error: unknown option '-i'");
}
