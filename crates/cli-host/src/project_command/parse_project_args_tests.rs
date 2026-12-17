// codechi:test zit
use super::parse_project_args::parse_project_args;
use super::project_args::ProjectArgs;
use ::shared::PROGRAM_NAME;

fn project_help_text() -> String {
    format!("Usage: {PROGRAM_NAME} project [options] [command]\n\nList, seed, pin, unpin or unregister the projects Ting manages\n\nOptions:\n  -h, --help                   display help for command\n\nCommands:\n  list [options]               List registered projects\n  seed <path>                  Give a worktree an index now, copied from its\n                               nearest sibling worktree that has one (exit 0\n                               indexed, 3 no sibling has one, 1 failed)\n  register [options] <folder>  Register a folder over a base (overlay unless\n                               --kind index; does not pin)\n  pin <path>                   Keep a project open in the Ting MCP server\n                               (never idle-released)\n  unpin <path>                 Let a pinned project be idle-released again\n  remove <path>                Unregister a project (deletes nothing)\n  help [command]               display help for command\n")
}
fn pin_help_text() -> String {
    format!("Usage: {PROGRAM_NAME} project pin [options] <path>\n\nKeep a project open in the Ting MCP server (never idle-released)\n\nOptions:\n  -h, --help  display help for command\n")
}
fn seed_help_text() -> String {
    format!("Usage: {PROGRAM_NAME} project seed [options] <path>\n\nGive a worktree an index now, copied from its nearest sibling worktree that has\none (exit 0 indexed, 3 no sibling has one, 1 failed)\n\nOptions:\n  -h, --help  display help for command\n")
}
fn list_help_text() -> String {
    format!("Usage: {PROGRAM_NAME} project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n")
}

fn parse(args: &[&str]) -> ProjectArgs {
    parse_project_args(&args.iter().map(|arg| (*arg).to_string()).collect::<Vec<_>>())
}

fn fail(args: &[&str], expected: &str) {
    match parse(args) {
        ProjectArgs::Fail(text) => assert_eq!(text, expected, "{args:?}"),
        _ => panic!("expected failure for {args:?}"),
    }
}

fn help(args: &[&str], expected: &str) {
    match parse(args) {
        ProjectArgs::Help(text) => assert_eq!(text, expected, "{args:?}"),
        _ => panic!("expected help for {args:?}"),
    }
}

#[test]
fn zut_registration_shape_accepts_list_and_each_path_command() {
    assert!(matches!(parse(&["list"]), ProjectArgs::List { json: false }));
    for flag in ["-j", "--json"] {
        assert!(matches!(parse(&["list", flag]), ProjectArgs::List { json: true }), "{flag}");
    }
    assert!(matches!(parse(&["seed", "p"]), ProjectArgs::Seed(path) if path == "p"));
    assert!(matches!(parse(&["pin", "p"]), ProjectArgs::Pin(path) if path == "p"));
    assert!(matches!(parse(&["unpin", "p"]), ProjectArgs::Unpin(path) if path == "p"));
    assert!(matches!(parse(&["remove", "p"]), ProjectArgs::Remove(path) if path == "p"));
    fail(&["list", "p"], "error: too many arguments for 'list'. Expected 0 arguments but got 1.\n");
    for cmd in ["seed", "pin", "unpin", "remove"] {
        fail(&[cmd], "error: missing required argument 'path'\n");
        fail(&[cmd, "a", "b"], &format!("error: too many arguments for '{cmd}'. Expected 1 argument but got 2.\n"));
    }
}

#[test]
fn zut_bare_project_fails_with_project_help() {
    fail(&[], &project_help_text());
}

#[test]
fn zut_help_command_and_project_help_options() {
    help(&["help"], &project_help_text());
    help(&["help", "list"], &list_help_text());
    help(&["help", "seed"], &seed_help_text());
    help(&["help", "pin"], &pin_help_text());
    help(&["-h"], &project_help_text());
    help(&["--help"], &project_help_text());
    help(&["-h", "pin"], &project_help_text());
    fail(&["help", "unknown"], &project_help_text());
}

#[test]
fn zut_leaf_help_precedes_unknown_options_and_argument_errors() {
    help(&["seed", "--help"], &seed_help_text());
    help(&["pin", "a", "-h"], &pin_help_text());
    help(&["pin", "--bad", "--help"], &pin_help_text());
    help(&["list", "extra", "--help"], &list_help_text());
}

#[test]
fn zut_unknown_commands_and_options_report_the_first_token() {
    fail(&["bogus"], "error: unknown command 'bogus'\n");
    fail(&["--bad", "other"], "error: unknown option '--bad'\n");
    fail(&["list", "--bad", "--worse"], "error: unknown option '--bad'\n");
    fail(&["list", "--json=x"], "error: unknown option '--json=x'\n");
    fail(&["-j", "list"], "error: unknown option '-j'\n");
    fail(&["pin", "--bad"], "error: unknown option '--bad'\n");
}

#[test]
fn zut_end_marker_and_negative_numbers_are_operands() {
    assert!(matches!(parse(&["pin", "--", "-x"]), ProjectArgs::Pin(path) if path == "-x"));
    assert!(matches!(parse(&["pin", "-12"]), ProjectArgs::Pin(path) if path == "-12"));
    fail(&["pin", "a", "--", "b"], "error: too many arguments for 'pin'. Expected 1 argument but got 2.\n");
    help(&["list", "--bad", "--", "--help"], &list_help_text());
}

#[test]
fn zut_list_options_are_consumed_even_after_an_unknown_and_short_options_split() {
    fail(&["list", "--bad", "-j"], "error: unknown option '--bad'\n");
    fail(&["list", "-jX"], "error: unknown option '-X'\n");
    assert!(matches!(parse(&["list", "-j", "--json"]), ProjectArgs::List { json: true }));
}

#[test]
fn zut_register_arguments() {
    use ::builder::registry::ProjectKind::{Index, Overlay};
    let register = |folder: &str, base: &str, kind| ProjectArgs::Register {
        folder: folder.into(), base: base.into(), kind,
    };
    let register_help = format!("Usage: {PROGRAM_NAME} project register [options] <folder>\n\nRegister a folder over a base (overlay unless --kind index; does not pin)\n\nOptions:\n  --base <base>  the working copy the folder is registered over\n  --kind <kind>  overlay or index (default: overlay)\n  -h, --help     display help for command\n");
    let cases: Vec<(Vec<&str>, ProjectArgs)> = vec![
        (vec!["register", "F", "--base", "B"], register("F", "B", Overlay)),
        (vec!["register", "F", "--base", "B", "--kind", "index"], register("F", "B", Index)),
        (vec!["register", "F", "--base", "B", "--kind", "overlay"], register("F", "B", Overlay)),
        (vec!["register", "F", "--base=B", "--kind=index"], register("F", "B", Index)),
        (vec!["register", "--base", "B", "F"], register("F", "B", Overlay)),
        (vec!["register", "F", "--base", "A", "--base", "B", "--kind", "overlay", "--kind", "index"], register("F", "B", Index)),
        (vec!["register", "F", "--base", "-x"], register("F", "-x", Overlay)),
        (vec!["register", "--help"], ProjectArgs::Help(register_help.clone())),
        (vec!["register", "F", "-h"], ProjectArgs::Help(register_help.clone())),
        (vec!["help", "register"], ProjectArgs::Help(register_help.clone())),
        (vec!["register", "F", "G", "--bad", "--kind", "bogus", "--help"], ProjectArgs::Help(register_help.clone())),
        (vec!["register", "F", "--base", "--help"], ProjectArgs::Help(register_help)),
        (vec!["register", "F", "--base"], ProjectArgs::Fail("error: option '--base <base>' argument missing\n".into())),
        (vec!["register", "F", "--kind"], ProjectArgs::Fail("error: option '--kind <kind>' argument missing\n".into())),
        (vec!["register", "F", "--base", "B", "--kind", "bogus"], ProjectArgs::Fail("error: option '--kind <kind>' argument 'bogus' is invalid. Allowed choices are overlay, index.\n".into())),
        (vec!["register", "F", "--bad", "--kind", "bogus", "--base"], ProjectArgs::Fail("error: option '--kind <kind>' argument 'bogus' is invalid. Allowed choices are overlay, index.\n".into())),
        (vec!["register", "F", "--bad", "--kind", "index", "--base"], ProjectArgs::Fail("error: option '--base <base>' argument missing\n".into())),
        (vec!["register", "F", "--base", "B", "--bad"], ProjectArgs::Fail("error: unknown option '--bad'\n".into())),
        (vec!["register", "F", "G", "--bad"], ProjectArgs::Fail("error: unknown option '--bad'\n".into())),
        (vec!["register", "--base", "B"], ProjectArgs::Fail("error: missing required argument 'folder'\n".into())),
        (vec!["register", "F", "G", "--base", "B"], ProjectArgs::Fail("error: too many arguments for 'register'. Expected 1 argument but got 2.\n".into())),
        (vec!["register", "F", "G"], ProjectArgs::Fail("error: too many arguments for 'register'. Expected 1 argument but got 2.\n".into())),
        (vec!["register", "F"], ProjectArgs::Fail("error: required option '--base <base>' not specified\n".into())),
    ];
    for (args, expected) in cases {
        assert_eq!(parse(&args), expected, "{args:?}");
    }
}
