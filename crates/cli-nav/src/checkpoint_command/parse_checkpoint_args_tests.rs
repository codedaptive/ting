// codechi:test zit
use super::parse_checkpoint_args::parse_checkpoint_args;

fn parse(args: &[&str]) -> Result<super::checkpoint_args::CheckpointArgs, String> {
    parse_checkpoint_args(&args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>())
}

#[test]
fn parses_path_and_flag_defaults() {
    let args = parse(&["."]).unwrap();
    assert_eq!(args.path.as_deref(), Some("."));
    assert!(!args.fresh && !args.json && !args.help);
}

#[test]
fn parses_fresh_and_json_options() {
    let args = parse(&["--fresh", "."]).unwrap();
    assert_eq!(args.path.as_deref(), Some("."));
    assert!(args.fresh && !args.json && !args.help);
    let args = parse(&["-j", "."]).unwrap();
    assert_eq!(args.path.as_deref(), Some("."));
    assert!(args.json && !args.fresh && !args.help);
    let args = parse(&["--json"]).unwrap();
    assert_eq!(args.path, None);
    assert!(args.json && !args.fresh && !args.help);
}

#[test]
fn parses_both_help_flags() {
    for flag in ["-h", "--help"] {
        assert!(parse(&[flag]).unwrap().help);
    }
}

#[test]
fn reports_unknown_option() {
    assert_eq!(parse(&["--bogus"]).err().as_deref(), Some("error: unknown option '--bogus'"));
}

#[test]
fn reports_excess_arguments() {
    assert_eq!(parse(&[".", "x"]).err().as_deref(), Some("error: too many arguments for 'checkpoint'. Expected 1 argument but got 2."));
}
