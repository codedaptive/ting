use super::*;

pub(super) fn validation_color_listing_flags_and_environment_follow_the_fork() {
    let p = fixture();
    let plain = masked(p.run(&["files", "--format", "flat", "--no-metadata"]));
    assert_eq!(plain.code, 0);
    assert!(!plain.out.contains('\x1b') && !plain.err.contains('\x1b'));
    let header_end = plain.out.find("\n\n").unwrap() + 1;
    let colored = Outcome {
        code: 0,
        out: format!("\x1b[1m{}\x1b[0m{}", &plain.out[..header_end], &plain.out[header_end..]),
        err: String::new(),
    };
    for args in [vec!["--color", "files", "--format", "flat", "--no-metadata"], vec!["files", "--format", "flat", "--no-metadata", "--color"]] {
        assert_eq!(masked(p.run(&args)), colored, "{args:?}");
    }
    assert_eq!(masked(p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &["files", "--format", "flat", "--no-metadata"])), colored);
    assert_eq!(masked(p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["--color", "files", "--format", "flat", "--no-metadata"])), colored);
    for args in [vec!["--no-color", "files", "--format", "flat", "--no-metadata"], vec!["files", "--format", "flat", "--no-metadata", "--no-color"], vec!["--color", "--no-color", "files", "--format", "flat", "--no-metadata"], vec!["--no-color", "--color", "files", "--format", "flat", "--no-metadata"]] {
        assert_eq!(masked(p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &args)), plain, "{args:?}");
    }
    assert_eq!(masked(p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["files", "--format", "flat", "--no-metadata"])), plain);
    let json = p.run(&["files", "-j"]);
    assert_eq!(p.run(&["--color", "files", "-j"]), json);
    assert!(!json.out.contains('\x1b') && !json.err.contains('\x1b'));
}

pub(super) fn validation_a_lone_color_flag_is_no_command_and_other_commands_are_unchanged() {
    let p = fixture();
    let usage = p.run(&[]);
    assert_eq!(usage.code, 1);
    assert_eq!(p.run(&["--no-color"]), usage);
    assert_eq!(p.run(&["--color", "--no-color"]), usage);
    let unknown = Outcome { code: 1, out: String::new(), err: "error: unknown command 'bogus'\n".to_string() };
    assert_eq!(p.run(&["bogus", "--color"]), unknown);
}

// ---- help (commander's implicit -h, --help) ----

/// `args` from an empty folder with no index.
fn without_index(args: &[&str]) -> Outcome {
    let tmp = TempDir::new("cli-nav-help");
    let server = crate::process::State::new(&tmp.join("state"));
    ccting(&tmp.path, &server.0, &[], args)
}

pub(super) fn validation_files_help_is_commanders_on_stdout_with_status_zero() {
    // commander 14 documented behaviour (inferred, not in the fork): the layout, stdout, status 0, no index needed,
    // and help winning over an unknown option.
    let help = format!(
        "Usage: {PROGRAM_NAME} files [options]\n\nShow project file structure from the index\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 --filter <dir>        Filter to files under this directory\n\
         \x20 --pattern <glob>      Filter files matching this glob pattern\n\
         \x20 --format <format>     Output format (tree, flat, grouped) (default: \"tree\")\n\
         \x20 --max-depth <number>  Maximum directory depth for tree format\n\
         \x20 --no-metadata         Hide file metadata (language, symbol count)\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    );
    for args in [vec!["files", "-h"], vec!["files", "--help"], vec!["files", "--format", "flat", "-h"], vec!["files", "--bogus", "--help"]] {
        assert_eq!(without_index(&args), Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
    }
}

pub(super) fn validation_node_help_is_commanders_on_stdout_with_status_zero() {
    // commander 14 documented behaviour (inferred, not in the fork): the description wrapped at 80 columns.
    let help = format!(
        "Usage: {PROGRAM_NAME} node [options] [name]\n\n\
         One symbol's source + caller/callee trail, or read a file with line numbers +\n\
         dependents (same output as the node MCP tool)\n\nOptions:\n\
         \x20 -p, --path <path>  Project path\n\
         \x20 -f, --file <file>  Treat as file mode (or disambiguate a symbol to this file)\n\
         \x20 --offset <number>  File mode: 1-based start line\n\
         \x20 --limit <number>   File mode: maximum lines\n\
         \x20 --symbols-only     File mode: just the symbol map + dependents\n\
         \x20 -h, --help         display help for command\n"
    );
    for args in [vec!["node", "-h"], vec!["node", "util", "--help"], vec!["--no-color", "node", "-h"]] {
        assert_eq!(without_index(&args), Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
    }
}
