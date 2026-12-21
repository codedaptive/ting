// codechi:test rit
use super::{grep_command::grep_command, grep_usage::grep_usage};
use cli_support::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = grep_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_option_prints_help_and_exits_0() {
    let cwd = Path::new("/grep-help-cwd-unused");
    let help = format!(
        "Usage: {} grep [options] <pattern>

Search every indexed file, with each hit grouped under its enclosing symbol and
the groups ranked by incoming edges

Options:
  --in <path>        Repo-relative path prefix to search under, e.g. \"src/db\"
  --fixed            Treat the pattern as a literal string, not a regex
  -i, --ignore-case  Case-insensitive match
  --strict           Leave name-matched (questionable) incoming calls out of the
                     in-edge counts and ranking
  --json             Print the structured result as JSON instead of text
  --limit <n>        Most hits to show (default: 300)
  -p, --path <path>  Project root to search (default: the nearest indexed
                     project at or above the current directory)
  -h, --help         display help for command\n",
        shared::PROGRAM_NAME
    );
    let error = |why: &str| (1, String::new(), format!("✗ {why}\n{}", grep_usage()));
    let rows: [(&[&str], (i32, String, String)); 8] = [
        (&["-h"], (0, help.clone(), String::new())),
        (&["--help"], (0, help.clone(), String::new())),
        (&["--bogus", "--help"], (0, help.clone(), String::new())),
        (&["needle", "--help"], (0, help.clone(), String::new())),
        (&["a", "b", "-h"], (0, help, String::new())),
        (&["--in", "--help"], error("missing <pattern>")),
        (&["--", "-h", "x"], error("one pattern only (got 2)")),
        (&["--help", "--in"], error("--in needs a path")),
    ];
    for (args, expected) in rows {
        assert_eq!(run(args, cwd), expected, "args {args:?}");
    }
}

mod integration {
    use super::run;
    use shared::{test_support::TempDir, PROGRAM_NAME};

    #[test]
    fn zit_missing_pattern_prints_usage() {
        let p = TempDir::new("grep-usage");
        assert_eq!(run(&[], &p.path), (1, String::new(), format!("✗ missing <pattern>\nusage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [--limit <n>] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n")));
    }
}
