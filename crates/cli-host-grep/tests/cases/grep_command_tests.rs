use cli_host_grep::grep_command;
use cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = grep_command(&cli_request_fake::no_contact(), &argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

mod integration {
    use super::run;
    use shared::{test_support::TempDir, PROGRAM_NAME};

    #[test]
    fn zit_missing_pattern_prints_usage() {
        let p = TempDir::new("grep-usage");
        assert_eq!(run(&[], &p.path), (1, String::new(), format!("✗ missing <pattern>\nusage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n")));
    }
}
