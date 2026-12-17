// codechi:test zit
use super::{orphans_cli_args::OrphansCliArgs, parse_orphans_cli_args::parse_orphans_cli_args};

fn parse(args: &[&str]) -> Result<Option<OrphansCliArgs>, String> {
    parse_orphans_cli_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn zut_base_is_not_required() {
    assert_eq!(parse(&[]).unwrap().unwrap(), OrphansCliArgs { base: None, json: false, path: None });
}

#[test]
fn zut_long_options() {
    assert_eq!(parse(&["--base", "main", "--json", "--path", "repo"]).unwrap().unwrap(), OrphansCliArgs {
        base: Some("main".into()), json: true, path: Some("repo".into()),
    });
}

#[test]
fn zut_short_options() {
    assert_eq!(parse(&["-b", "main", "-p", "repo"]).unwrap().unwrap(), OrphansCliArgs {
        base: Some("main".into()), json: false, path: Some("repo".into()),
    });
}

#[test]
fn zut_base_equals_value() {
    assert_eq!(parse(&["--base=x"]).unwrap().unwrap().base.as_deref(), Some("x"));
}

#[test]
fn zut_base_attached_short_value() {
    assert_eq!(parse(&["-bx"]).unwrap().unwrap().base.as_deref(), Some("x"));
}

#[test]
fn zut_repeated_options_keep_last_values() {
    let args = parse(&["-b", "first", "--base=last", "--path", "old", "-p", "new", "--json", "--json"]).unwrap().unwrap();
    assert_eq!(args, OrphansCliArgs { base: Some("last".into()), json: true, path: Some("new".into()) });
}

#[test]
fn zut_missing_base_value_preserves_commander_error() {
    assert_eq!(parse(&["-b"]).unwrap_err(), "error: option '-b, --base <ref>' argument missing");
}

#[test]
fn zut_missing_path_value_preserves_commander_error() {
    assert_eq!(parse(&["--path"]).unwrap_err(), "error: option '-p, --path <path>' argument missing");
}

#[test]
fn zut_unknown_option_preserves_commander_error() {
    assert_eq!(parse(&["--bogus"]).unwrap_err(), "error: unknown option '--bogus'");
}

#[test]
fn zut_positional_argument_preserves_commander_error() {
    assert_eq!(parse(&["extra"]).unwrap_err(), "error: too many arguments for 'orphans'. Expected 0 arguments but got 1.");
}

#[test]
fn zut_help_only_when_read_as_a_switch() {
    assert_eq!(parse(&["-b", "-h"]), Ok(Some(OrphansCliArgs { base: Some("-h".into()), json: false, path: None })));
    assert_eq!(parse(&["-h"]), Ok(None));
}
