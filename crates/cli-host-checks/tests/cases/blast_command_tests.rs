use cli_host_checks::blast_command;
use cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = blast_command(&cli_request_fake::no_contact(), &argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

mod integration {
    use super::run;
    use shared::test_support::TempDir;

    #[test]
    fn invalid_arguments_fail_before_project_lookup() {
        let p = TempDir::new("blast-options");
        let dir = p.path.to_str().unwrap();
        assert_eq!(run(&["--base"], &p.path), (1, String::new(), "error: option '-b, --base <ref>' argument missing\n".into()));
        assert_eq!(run(&["--formt", "json", "-p", dir], &p.path), (1, String::new(), "error: unknown option '--formt'\n".into()));
        assert_eq!(run(&["foo", "-p", dir], &p.path), (1, String::new(), "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n".into()));
    }

}
