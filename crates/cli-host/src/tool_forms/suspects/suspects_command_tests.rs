// codechi:test rit
use super::suspects_command::suspects_command;
use cli_support::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = suspects_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

/// Every row is answered before the server is contacted, so the working directory need not exist.
#[test]
fn zut_help_option_prints_help_and_exits_0() {
    let cwd = Path::new("/suspects-help-cwd-unused");
    let help = format!(
        "Usage: {} suspects [options]\n\
        \n\
        List call edges the resolver bound by name only (std-collision (Rust and Swift),\n\
        missing-import, several-definitions, low-confidence)\n\
        \n\
        Edge confidence is a ranking of how the edge was bound, not a probability.\n\
        \n\
        Options:\n\
        \x20 -p, --path <path>    Project path (default: the nearest indexed project at or\n\
        \x20                      above the current directory)\n\
        \x20 --json               Print {{ version: 1, suspects }} as JSON\n\
        \x20 -l, --limit <n|all>  How many targets to list, or \"all\" (default: 50)\n\
        \x20 -e, --edges <n>      Sample edges listed per target (default: 5)\n\
        \x20 -h, --help           display help for command\n",
        shared::PROGRAM_NAME
    );
    let rows: [(&[&str], (i32, String, String)); 7] = [
        (&["-h"], (0, help.clone(), String::new())),
        (&["--help"], (0, help.clone(), String::new())),
        (&["--bogus", "--help"], (0, help.clone(), String::new())),
        (&["-l", "0", "-h"], (0, help.clone(), String::new())),
        (&["--", "-h"], (1, String::new(), "error: too many arguments for 'suspects'. Expected 0 arguments but got 1.\n".into())),
        (&["-l", "-h"], (1, String::new(), "✗ --limit must be a positive integer or \"all\", got \"-h\".\n".into())),
        (&["-e", "-h"], (1, String::new(), "✗ --edges must be a non-negative integer, got \"-h\".\n".into())),
    ];
    for (args, expected) in rows {
        assert_eq!(run(args, cwd), expected, "args {args:?}");
    }
}

mod integration {
    use super::run;
    use shared::test_support::TempDir;

    #[test]
    fn rit_invalid_limit_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-limit");
        for value in ["0", "x"] {
            assert_eq!(run(&["-l", value], &p.path), (1, String::new(), format!("✗ --limit must be a positive integer or \"all\", got \"{value}\".\n")));
        }
    }

    #[test]
    fn rit_invalid_edges_is_reported_before_root_lookup() {
        let p = TempDir::new("suspects-edges");
        for value in ["-1", "x"] {
            assert_eq!(run(&["-e", value], &p.path), (1, String::new(), format!("✗ --edges must be a non-negative integer, got \"{value}\".\n")));
        }
    }

    #[test]
    fn rit_limit_is_validated_before_edges() {
        let p = TempDir::new("suspects-order");
        assert_eq!(run(&["-l", "0", "-e", "x"], &p.path), (1, String::new(), "✗ --limit must be a positive integer or \"all\", got \"0\".\n".into()));
    }

    #[test]
    fn zit_positional_arguments_are_rejected() {
        let p = TempDir::new("suspects-positional");
        assert_eq!(run(&["unexpected"], &p.path), (1, String::new(), "error: too many arguments for 'suspects'. Expected 0 arguments but got 1.\n".into()));
    }

    #[test]
    fn zit_unknown_option_is_rejected() {
        let p = TempDir::new("suspects-unknown");
        assert_eq!(run(&["--bogus"], &p.path), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }
}
