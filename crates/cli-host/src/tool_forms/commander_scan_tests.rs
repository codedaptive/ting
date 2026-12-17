// codechi:test zut
use super::commander_scan::commander_scan;

const DECLARATIONS: [&str; 2] = ["-v, --value <v>", "--flag"];

type Scanned = Result<(Vec<(&'static str, Option<String>)>, Vec<String>), String>;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|s| s.to_string()).collect()
}

#[test]
fn zut_commander_scan_returns_options_and_positionals_in_order() {
    let rows: [(&str, &[&str], Scanned); 3] = [
        (
            "plain words interleaved with options",
            &["a", "--flag", "b", "-v", "x", "c"],
            Ok((vec![("--flag", None), ("-v, --value <v>", Some("x".into()))], strings(&["a", "b", "c"]))),
        ),
        (
            "lone dash and negative number kept as typed",
            &["-", "-v", "1", "-5"],
            Ok((vec![("-v, --value <v>", Some("1".into()))], strings(&["-", "-5"]))),
        ),
        (
            "everything after -- including option-looking tokens",
            &["a", "--flag", "--", "--value", "-v", "b"],
            Ok((vec![("--flag", None)], strings(&["a", "--value", "-v", "b"]))),
        ),
    ];
    for (name, args, expected) in rows {
        let got = commander_scan(&DECLARATIONS, &strings(args)).map(|scan| (scan.options, scan.positionals));
        assert_eq!(got, expected, "{name}");
    }
}

type HelpScanned = Result<(Vec<(&'static str, Option<String>)>, Vec<String>, bool), String>;

#[test]
fn zut_commander_scan_reads_a_declared_help_switch() {
    const WITH_HELP: &[&str] = &["-p, --path <path>", "-h, --help"];
    const NO_HELP: &[&str] = &["-p, --path <path>"];
    let rows: [(&str, &[&str], &[&str], HelpScanned); 4] = [
        ("help read as a switch", WITH_HELP, &["-h", "a"], Ok((vec![("-h, --help", None)], strings(&["a"]), true))),
        ("help wins over an earlier unknown", WITH_HELP, &["--bogus", "--help"], Ok((vec![("-h, --help", None)], vec![], true))),
        ("help taken as a value", WITH_HELP, &["-p", "-h"], Ok((vec![("-p, --path <path>", Some("-h".into()))], vec![], false))),
        ("help not declared", NO_HELP, &["--help"], Err("error: unknown option '--help'".into())),
    ];
    for (name, declarations, args, expected) in rows {
        let got = commander_scan(declarations, &strings(args)).map(|scan| (scan.options, scan.positionals, scan.help));
        assert_eq!(got, expected, "{name}: args {args:?}");
    }
}
