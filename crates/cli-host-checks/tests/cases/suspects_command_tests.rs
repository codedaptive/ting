use cli_host_checks::suspects_command;
use cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = suspects_command(&cli_request_fake::no_contact(), &argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

mod integration {
    use super::run;
    use shared::test_support::TempDir;

    #[test]
    fn limit_then_edges_are_validated_before_root_lookup() {
        let p = TempDir::new("suspects-values");
        for value in ["0", "x"] {
            assert_eq!(run(&["-l", value], &p.path), (1, String::new(), format!("✗ --limit must be a positive integer or \"all\", got \"{value}\".\n")));
        }
        for value in ["-1", "x"] {
            assert_eq!(run(&["-e", value], &p.path), (1, String::new(), format!("✗ --edges must be a non-negative integer, got \"{value}\".\n")));
        }
        assert_eq!(run(&["-l", "0", "-e", "x"], &p.path), (1, String::new(), "✗ --limit must be a positive integer or \"all\", got \"0\".\n".into()));
    }

    #[test]
    fn suspects_rejects_positionals_and_unknown_options() {
        let p = TempDir::new("suspects-options");
        assert_eq!(run(&["unexpected"], &p.path), (1, String::new(), "error: too many arguments for 'suspects'. Expected 0 arguments but got 1.\n".into()));
        assert_eq!(run(&["--bogus"], &p.path), (1, String::new(), "error: unknown option '--bogus'\n".into()));
    }

}
