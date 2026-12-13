use cli_host_validation::{OrphansCliArgs, parse_orphans_cli_args};

fn parse(args: &[&str]) -> Result<Option<OrphansCliArgs>, String> {
    parse_orphans_cli_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn long_short_and_repeated_options_keep_the_last_value() {
    assert_eq!(parse(&["--base", "main", "--json", "--path", "repo"]).unwrap().unwrap(), OrphansCliArgs {
        base: Some("main".into()), json: true, path: Some("repo".into()),
    });
    assert_eq!(parse(&["-bx"]).unwrap().unwrap().base.as_deref(), Some("x"));
    let args = parse(&["-b", "first", "--base=last", "--path", "old", "-p", "new", "--json", "--json"]).unwrap().unwrap();
    assert_eq!(args, OrphansCliArgs { base: Some("last".into()), json: true, path: Some("new".into()) });
}

#[test]
fn missing_values_name_the_declaration() {
    assert_eq!(parse(&["-b"]).unwrap_err(), "error: option '-b, --base <ref>' argument missing");
    assert_eq!(parse(&["--path"]).unwrap_err(), "error: option '-p, --path <path>' argument missing");
}

#[test]
fn zut_help_only_when_read_as_a_switch() {
    assert_eq!(parse(&["-b", "-h"]), Ok(Some(OrphansCliArgs { base: Some("-h".into()), json: false, path: None })));
    assert_eq!(parse(&["-h"]), Ok(None));
}
