use cli_host_validation::blast_asks_help;

#[test]
fn blast_help_is_a_switch_and_never_an_option_value() {
    assert_eq!(blast_asks_help(&[]), Ok(false));
    for flag in ["-h", "--help"] {
        assert_eq!(blast_asks_help(&[flag.into()]), Ok(true));
        assert_eq!(blast_asks_help(&["--base".into(), flag.into()]), Ok(false));
    }
    assert_eq!(blast_asks_help(&["--unknown".into()]), Err("error: unknown option '--unknown'".into()));
    assert_eq!(blast_asks_help(&["--base".into()]), Err("error: option '-b, --base <ref>' argument missing".into()));
}
