// codechi:test rit
use super::nav_command;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// Runs `command args` from `cwd`; returns the status (None for an unhandled command), stdout and stderr.
fn nav(command: &str, args: &[&str], cwd: &Path) -> (Option<i32>, String, String) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = nav_command(command, &args, cwd, &UNICODE_GLYPHS, &mut out, &mut err);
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
fn an_unknown_option_is_commanders_error_before_anything_else() {
    let tmp = TempDir::new("nav-unknown");
    assert_eq!(nav("node", &["--bogus"], &tmp.path), refused("error: unknown option '--bogus'"));
    assert_eq!(nav("node", &["util", "-x"], &tmp.path), refused("error: unknown option '-x'"));
    assert_eq!(nav("files", &["--bogus"], &tmp.path), refused("error: unknown option '--bogus'"));
    // Each command takes its own options only; node's --json also needs --file and --symbols-only.
    assert_eq!(nav("files", &["--symbols-only"], &tmp.path), refused("error: unknown option '--symbols-only'"));
    assert_eq!(nav("node", &["util", "--json"], &tmp.path), refused(&format!("{} --json lists a file's symbols: pass --file <path> with --symbols-only.", UNICODE_GLYPHS.err)));
    assert_eq!(nav("node", &["util", "--no-metadata"], &tmp.path), refused("error: unknown option '--no-metadata'"));
}

#[test]
fn an_option_without_its_value_is_commanders_error() {
    let tmp = TempDir::new("nav-missing");
    for (command, option, flags) in [
        ("node", "-p", "-p, --path <path>"),
        ("node", "--path", "-p, --path <path>"),
        ("node", "-f", "-f, --file <file>"),
        ("node", "--offset", "--offset <number>"),
        ("node", "--limit", "--limit <number>"),
        ("files", "-p", "-p, --path <path>"),
        ("files", "--filter", "--filter <dir>"),
        ("files", "--pattern", "--pattern <glob>"),
        ("files", "--format", "--format <format>"),
        ("files", "--max-depth", "--max-depth <number>"),
    ] {
        let expected = refused(&format!("error: option '{flags}' argument missing"));
        assert_eq!(nav(command, &[option], &tmp.path), expected, "{command} {option}");
    }
}

#[test]
fn excess_positional_arguments_are_commanders_error() {
    let tmp = TempDir::new("nav-excess");
    assert_eq!(
        nav("node", &["a", "b"], &tmp.path),
        refused("error: too many arguments for 'node'. Expected 1 argument but got 2.")
    );
    assert_eq!(
        nav("files", &["src"], &tmp.path),
        refused("error: too many arguments for 'files'. Expected 0 arguments but got 1.")
    );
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
