use cli_nav_checkpoint::checkpoint_command;
use cli_support_terminal::UNICODE_GLYPHS;
use std::path::Path;

fn invoke(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = checkpoint_command(&cli_request_fake::no_contact(), &args, cwd, &UNICODE_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn parse_error_goes_to_stderr() {
    let extra = "error: too many arguments for 'checkpoint'. Expected 1 argument but got 2.\n";
    assert_eq!(invoke(&[".", "x"], Path::new("/")), (1, String::new(), extra.into()));
    assert_eq!(invoke(&["--bogus"], Path::new("/")), (1, String::new(), "error: unknown option '--bogus'\n".into()));
}

#[test]
fn help_goes_to_stdout_without_index() {
    let (code, out, err) = invoke(&["-h"], Path::new("/"));
    assert_eq!(code, 0);
    assert!(out.starts_with(&format!("Usage: {} checkpoint [options] [path]\n\n", shared::PROGRAM_NAME)));
    assert!(out.ends_with("  -h, --help  display help for command\n"));
    assert_eq!(err, "");
}
