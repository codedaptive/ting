// codechi:test rit
use super::blast_command::blast_command;
use cli_support::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = blast_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_option_prints_help_and_exits_0() {
    let cwd = Path::new("/blast-help-cwd-unused");
    let help = format!(
        r#"Usage: {} blast [options]

List the symbols and files that depend on the lines changed since a base ref,
grouped by directory

Options:
  -b, --base <ref>                   Git ref to compare against, e.g.
                                     "origin/main" or a tag (default: the
                                     uncommitted changes against HEAD, or the
                                     last commit when the tree is clean)
  -d, --depth <n|all>                How many dependent hops to walk, or "all"
                                     for the full closure (default: 2)
  -f, --format <text|json|markdown>  Output format (default: text)
  -p, --path <path>                  Project path (default: the nearest indexed
                                     project at or above the current directory)
  --strict                           Leave out dependents reached only through
                                     name-matched (questionable) call edges
                                     instead of marking them
  -h, --help                         display help for command
"#,
        shared::PROGRAM_NAME
    );
    let rows: [(&[&str], (i32, String, String)); 7] = [
        (&["-h"], (0, help.clone(), String::new())),
        (&["--help"], (0, help.clone(), String::new())),
        (&["--bogus", "--help"], (0, help.clone(), String::new())),
        (&["foo", "--help"], (0, help.clone(), String::new())),
        (&["--strict", "-h"], (0, help, String::new())),
        (&["--", "-h"], (1, String::new(), "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n".into())),
        (&["--help", "--base"], (1, String::new(), "error: option '-b, --base <ref>' argument missing\n".into())),
    ];
    for (args, expected) in rows {
        assert_eq!(run(args, cwd), expected, "args {args:?}");
    }
}

mod integration {
    use super::run;
    use shared::test_support::TempDir;

    #[test]
    fn zit_missing_base_is_reported_before_root_lookup() {
        let p = TempDir::new("blast-parse");
        assert_eq!(run(&["--base"], &p.path), (1, String::new(), "error: option '-b, --base <ref>' argument missing\n".into()));
    }

    #[test]
    fn zit_unknown_option_is_refused_before_root_lookup() {
        let p = TempDir::new("blast-unknown");
        let dir = p.path.to_str().unwrap();
        assert_eq!(run(&["--formt", "json", "-p", dir], &p.path), (1, String::new(), "error: unknown option '--formt'\n".into()));
    }

    #[test]
    fn zit_positional_is_refused_before_root_lookup() {
        let p = TempDir::new("blast-positional");
        let dir = p.path.to_str().unwrap();
        assert_eq!(run(&["foo", "-p", dir], &p.path), (1, String::new(), "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n".into()));
    }
}
