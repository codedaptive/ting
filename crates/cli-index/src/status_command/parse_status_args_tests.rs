// codechi:test zit
use super::parse_status_args::parse_status_args;
use super::status_args::StatusArgs;

fn parse(args: &[&str]) -> Result<StatusArgs, String> {
    parse_status_args(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
}

#[test]
fn accepts_json_short_long_and_grouped_flags() {
    for flag in ["-j", "--json", "-jj"] {
        assert_eq!(parse(&[flag, "project"]), Ok(StatusArgs { path: Some("project".into()), json: true }));
    }
}

#[test]
fn end_marker_and_single_dash_are_paths() {
    assert_eq!(parse(&["--", "-j"]), Ok(StatusArgs { path: Some("-j".into()), json: false }));
    assert_eq!(parse(&["-"]), Ok(StatusArgs { path: Some("-".into()), json: false }));
}

#[test]
fn unknown_long_option_is_reported() {
    assert_eq!(parse(&["--strict"]), Err("error: unknown option '--strict'".into()));
}

#[test]
fn unknown_grouped_option_reports_its_letter() {
    assert_eq!(parse(&["-jx"]), Err("error: unknown option '-x'".into()));
}

#[test]
fn too_many_positionals_report_the_count() {
    assert_eq!(parse(&["one", "two", "three"]), Err("error: too many arguments for 'status'. Expected 1 argument but got 3.".into()));
}
