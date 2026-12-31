// codechi:test zit
//! The `cycles` option declarations as the parser reads them: `-j, --json` only, and no `-p/--path` (the path is
//! the `[path]` positional; fork 4fdda779 src/bin/codegraph.ts:3160-3162).

use super::super::support::parse_nav_args;
use super::CYCLES_OPTIONS;

fn parse(args: &[&str]) -> Result<Vec<String>, String> {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    parse_nav_args("cycles", &args, CYCLES_OPTIONS, 1).map(|parsed| {
        let mut keys: Vec<String> = parsed.options.into_keys().collect();
        keys.sort();
        keys
    })
}

#[test]
fn zut_short_and_long_json_flags_both_set_json() {
    for flag in ["-j", "--json"] {
        assert_eq!(parse(&[flag]), Ok(vec!["--json".to_string()]), "{flag}");
    }
}

#[test]
fn zut_path_option_is_unknown_because_the_path_is_positional() {
    assert_eq!(parse(&["-p", "x"]), Err("error: unknown option '-p'".to_string()));
}
