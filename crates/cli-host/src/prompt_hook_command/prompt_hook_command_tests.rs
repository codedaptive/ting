// codechi:test rit
use super::prompt_hook_command::prompt_hook_command;
use cli_support::ASCII_GLYPHS;
use shared::PROGRAM_NAME;
use std::io::{self, Read};
use std::path::Path;

struct PanicReader;
impl Read for PanicReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { panic!("input was read") }
}
fn run_args(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = prompt_hook_command(&args, Path::new("/work"), &mut PanicReader, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
#[test]
fn zut_help_options_return_help_without_reading_input() {
    for flag in ["-h", "--help"] {
        assert_eq!(run_args(&[flag]), (0, format!("Usage: {PROGRAM_NAME} prompt-hook [options]\n\nClaude UserPromptSubmit hook: inject Ting context for structural prompts (reads {{prompt,cwd}} JSON on stdin)\n\nOptions:\n  -h, --help  display help for command\n"), String::new()));
    }
}
#[test]
fn zut_unknown_option_returns_error_without_reading_input() {
    assert_eq!(run_args(&["--wat"]), (1, String::new(), "error: unknown option '--wat'\n".into()));
}
#[test]
fn zut_positionals_return_error_and_count_without_reading_input() {
    assert_eq!(run_args(&["one"]), (1, String::new(), "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got 1.\n".into()));
    assert_eq!(run_args(&["one", "two"]), (1, String::new(), "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got 2.\n".into()));
}
