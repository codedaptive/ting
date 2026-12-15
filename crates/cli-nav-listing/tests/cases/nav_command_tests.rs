use cli_nav_listing::nav_command;
use ::cli_support_terminal::UNICODE_GLYPHS;
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// Runs `command args` from `cwd`; returns the status (None for an unhandled command), stdout and stderr.
fn nav(command: &str, args: &[&str], cwd: &Path) -> (Option<i32>, String, String) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = nav_command(&cli_request_fake::no_contact(), command, &args, cwd, &UNICODE_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn refused(text: &str) -> (Option<i32>, String, String) {
    (Some(1), String::new(), format!("{text}\n"))
}

#[test]
fn callers_callees_and_impact_need_their_symbol_before_anything_else() {
    let tmp = TempDir::new("nav-graph-missing-symbol");
    for command in ["callers", "callees", "impact"] {
        assert_eq!(nav(command, &[], &tmp.path), refused("error: missing required argument 'symbol'"), "{command}");
        assert_eq!(nav(command, &["-j"], &tmp.path), refused("error: missing required argument 'symbol'"), "{command}");
        // Commander reports an unknown option before a missing argument.
        assert_eq!(nav(command, &["--bogus"], &tmp.path), refused("error: unknown option '--bogus'"), "{command}");
        assert_eq!(
            nav(command, &["a", "b"], &tmp.path),
            refused(&format!("error: too many arguments for '{command}'. Expected 1 argument but got 2."))
        );
    }
}

#[test]
fn callers_callees_and_impact_take_their_own_options_only() {
    let tmp = TempDir::new("nav-graph-options");
    for (command, option, flags) in [
        ("callers", "-p", "-p, --path <path>"),
        ("callers", "-f", "-f, --file <path>"),
        ("callers", "--file", "-f, --file <path>"),
        ("callers", "-l", "-l, --limit <number>"),
        ("callees", "--limit", "-l, --limit <number>"),
        ("impact", "-f", "-f, --file <path>"),
        ("impact", "-d", "-d, --depth <number>"),
        ("impact", "--depth", "-d, --depth <number>"),
    ] {
        let expected = refused(&format!("error: option '{flags}' argument missing"));
        assert_eq!(nav(command, &["x", option], &tmp.path), expected, "{command} {option}");
    }
    for (command, option) in [("impact", "-l"), ("impact", "--limit"), ("callers", "-d"), ("callees", "--depth"), ("callers", "--symbols-only")] {
        assert_eq!(nav(command, &["x", option, "1"], &tmp.path), refused(&format!("error: unknown option '{option}'")), "{command} {option}");
    }
}

#[test]
fn node_without_a_symbol_or_a_file_asks_for_one_before_looking_for_an_index() {
    let tmp = TempDir::new("nav-node-empty");
    let text = format!(
        "{} Pass a symbol name (e.g. '{PROGRAM_NAME} node parseToken') or a file (e.g. '{PROGRAM_NAME} node -f src/auth.ts', or '{PROGRAM_NAME} node src/auth.ts').",
        UNICODE_GLYPHS.err
    );
    assert_eq!(nav("node", &[], &tmp.path), refused(&text));
    let path = tmp.path.to_str().unwrap();
    assert_eq!(nav("node", &["-p", path, "--symbols-only"], &tmp.path), refused(&text));
}

#[test]
fn help_is_the_commands_help_on_stdout_with_status_zero_and_no_index_needed() {
    // Commander 14's documented behaviour (not in the fork): help goes to stdout and exits 0 before symbol,
    // index, unknown-option and positional-count checks; a missing option value still fails during parsing.
    let tmp = TempDir::new("nav-help");
    for (command, usage) in [
        ("node", "node [options] [name]"),
        ("files", "files [options]"),
        ("callers", "callers [options] <symbol>"),
        ("callees", "callees [options] <symbol>"),
        ("impact", "impact [options] <symbol>"),
        ("query", "query [options] <search>"),
    ] {
        for args in [vec!["-h"], vec!["--help"], vec!["x", "--bogus", "-h"]] {
            let (code, out, err) = nav(command, &args, &tmp.path);
            assert_eq!((code, err.as_str()), (Some(0), ""), "{command} {args:?}");
            assert!(out.starts_with(&format!("Usage: {PROGRAM_NAME} {usage}\n\n")), "{command} {args:?}: {out}");
            assert!(out.ends_with("display help for command\n"), "{command} {args:?}: {out}");
        }
    }
}

#[test]
fn query_rejects_invalid_arguments_before_contacting_the_server() {
    let tmp = TempDir::new("query-usage");
    for (args, message) in [
        (&[][..], "missing required argument 'search'"),
        (&["auth", "--fresh"], "unknown option '--fresh'"),
        (&["auth", "-f", "a.ts"], "unknown option '-f'"),
        (&["auth", "-l"], "option '-l, --limit <number>' argument missing"),
        (&["auth", "-k"], "option '-k, --kind <kind>' argument missing"),
        (&["a", "b"], "too many arguments for 'query'. Expected 1 argument but got 2."),
    ] {
        assert_eq!(nav("query", args, &tmp.path), refused(&format!("error: {message}")), "{args:?}");
    }
}
