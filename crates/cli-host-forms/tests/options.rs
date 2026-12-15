use cli_host_forms::{command_help, commander_scan};

#[test]
fn scan_keeps_positionals_and_stops_at_the_double_dash() {
    let flags = ["-l, --limit <n>", "-h, --help"];
    let args = ["-l2", "--limit=3", "-.5e-2", "-", "--", "--help", "-4"].map(String::from);
    let scan = commander_scan(&flags, &args).unwrap();
    assert_eq!(scan.options, [(flags[0], Some("2".into())), (flags[0], Some("3".into()))]);
    assert_eq!(scan.positionals, ["-.5e-2", "-", "--help", "-4"]);
    assert!(!scan.help);
    let scan = commander_scan(&flags, &["--bad".into(), "-h".into()]).unwrap();
    assert!(scan.help);
    assert_eq!(scan.options, [(flags[1], None)]);
    assert_eq!(commander_scan(&flags, &["--help=x".into()]).err().unwrap(), "error: unknown option '--help=x'");
}

#[test]
fn command_help_aligns_options_and_reports_a_refused_write() {
    let (mut out, mut err) = (vec![], vec![]);
    let rows = [("-h", "help"), ("--long", "more")];
    assert_eq!(command_help("other", &rows, &mut out, &mut err), 0);
    assert_eq!(String::from_utf8(out).unwrap(), format!(
        "Usage: {} other [options]\n\nOptions:\n  -h      help\n  --long  more\n", shared::PROGRAM_NAME,
    ));
    let mut out = Vec::new();
    assert_eq!(command_help("blast", &[], &mut out, &mut err), 0);
    assert!(String::from_utf8(out).unwrap().contains("blast [options]\n\nList the symbols"));
    assert!(err.is_empty());
    assert_eq!(command_help("blast", &[], &mut &mut [][..], &mut err), 1);
    assert!(String::from_utf8(err).unwrap().starts_with("✗ blast failed: "));
}
