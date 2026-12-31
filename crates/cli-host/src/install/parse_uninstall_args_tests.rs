// codechi:test zut
use super::parse_uninstall_args::parse_uninstall_args;

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn zut_yes_flags_are_accepted_without_enabling_help() {
    for input in [vec![], vec!["-y"], vec!["--yes"]] {
        assert!(!parse_uninstall_args(&args(&input)).unwrap().help);
    }
}

#[test]
fn zut_help_flags_enable_help() {
    for input in [vec!["-h"], vec!["--help"], vec!["--yes", "-h"]] {
        assert!(parse_uninstall_args(&args(&input)).unwrap().help);
    }
}

#[test]
fn zut_unknown_option_errors() {
    assert_eq!(parse_uninstall_args(&args(&["--force"])).err().unwrap(), "unknown option '--force'");
}
