use cli_host_harness::parse_uninstall_args;

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn zut_unknown_option_errors() {
    assert_eq!(parse_uninstall_args(&args(&["--force"])).err().unwrap(), "unknown option '--force'");
}

#[test]
fn help_and_confirmation_are_independent() {
    for flags in [&[][..], &["-y"], &["--yes"]] {
        assert!(!parse_uninstall_args(&args(flags)).unwrap().help);
        for help in ["-h", "--help"] {
            let mut words = args(flags);
            words.push(help.into());
            assert!(parse_uninstall_args(&words).unwrap().help);
        }
    }
}
