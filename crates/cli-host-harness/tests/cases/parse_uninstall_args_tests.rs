use cli_host_harness::parse_uninstall_args;

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn zut_unknown_option_errors() {
    assert_eq!(parse_uninstall_args(&args(&["--force"])).err().unwrap(), "unknown option '--force'");
}
