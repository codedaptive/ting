// codechi:test zut
use super::blast_asks_help::blast_asks_help;

fn refuse(args: &[&str]) -> Option<String> {
    blast_asks_help(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).err()
}

#[test]
fn zut_misspelled_option_is_unknown() {
    assert_eq!(refuse(&["--formt", "json"]).as_deref(), Some("error: unknown option '--formt'"));
}

#[test]
fn zut_positional_is_too_many_arguments() {
    assert_eq!(refuse(&["foo"]).as_deref(), Some("error: too many arguments for 'blast'. Expected 0 arguments but got 1."));
}

#[test]
fn zut_strict_with_a_value_is_unknown() {
    assert_eq!(refuse(&["--strict=yes"]).as_deref(), Some("error: unknown option '--strict=yes'"));
}

#[test]
fn zut_value_flag_last_names_its_declaration() {
    assert_eq!(refuse(&["--base"]).as_deref(), Some("error: option '-b, --base <ref>' argument missing"));
    assert_eq!(refuse(&["-d"]).as_deref(), Some("error: option '-d, --depth <n|all>' argument missing"));
    assert_eq!(refuse(&["--format"]).as_deref(), Some("error: option '-f, --format <text|json|markdown>' argument missing"));
    assert_eq!(refuse(&["-p"]).as_deref(), Some("error: option '-p, --path <path>' argument missing"));
}

#[test]
fn zut_separator_makes_the_rest_positional() {
    assert_eq!(refuse(&["--", "--strict"]).as_deref(), Some("error: too many arguments for 'blast'. Expected 0 arguments but got 1."));
}

#[test]
fn zut_short_value_flag_takes_a_dash_token() {
    assert_eq!(refuse(&["-b", "-x"]), None);
}

#[test]
fn zut_clean_full_argv_is_not_refused() {
    assert_eq!(refuse(&["--base", "main", "-d", "all", "--format=json", "-p", ".", "--strict"]), None);
    assert_eq!(refuse(&["-bmain", "-d3", "-fmarkdown", "-p.", "--depth", "-1"]), None);
}

#[test]
fn zut_help_only_when_read_as_a_switch() {
    for (args, help) in [(&["-b", "-h"][..], false), (&["--path", "--help"], false), (&["-h"], true)] {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        assert_eq!(blast_asks_help(&argv), Ok(help), "args {args:?}");
    }
}
