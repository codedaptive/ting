// codechi:test rit
use super::orphans_command::orphans_command;
use cli_support::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = orphans_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_option_prints_help_and_exits_0() {
    let cwd = Path::new("/orphans-help-cwd-unused");
    let help = format!(
        r#"Usage: {} orphans [options]

List the symbols added since the merge base of a base ref and HEAD with no
callers found

Options:
  -b, --base <ref>   Git ref the branch is compared against, e.g. "origin/main"
                     or a tag (required)
  --json             Output as JSON
  -p, --path <path>  Project path (default: the nearest indexed project at or
                     above the current directory)
  -h, --help         display help for command
"#,
        shared::PROGRAM_NAME
    );
    let rows: [(&[&str], (i32, String, String)); 7] = [
        (&["-h"], (0, help.clone(), String::new())),
        (&["--help"], (0, help.clone(), String::new())),
        (&["--bogus", "--help"], (0, help.clone(), String::new())),
        (&["extra", "--help"], (0, help.clone(), String::new())),
        (&["--json", "-h"], (0, help, String::new())),
        (&["--", "-h"], (1, String::new(), "error: too many arguments for 'orphans'. Expected 0 arguments but got 1.\n".into())),
        (&["--help", "-b"], (1, String::new(), "error: option '-b, --base <ref>' argument missing\n".into())),
    ];
    for (args, expected) in rows {
        assert_eq!(run(args, cwd), expected, "args {args:?}");
    }
}

mod integration {
    use super::run;
    use shared::test_support::TempDir;
    use std::path::Path;

    #[test]
    fn zit_unknown_option_is_rejected_before_project_lookup() {
        assert_eq!(run(&["--bogus"], Path::new(".")), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }

    #[test]
    fn zit_missing_or_empty_base_is_refused_before_index_lookup() {
        let p = TempDir::new("cli-orphans-base-no-index");
        let dir = p.path.to_str().unwrap();
        let refusal = "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n";
        for args in [&["-p", dir][..], &["--base", "", "-p", dir]] {
            assert_eq!(run(args, &p.path), (1, String::new(), refusal.into()), "{args:?}");
        }
    }
}
