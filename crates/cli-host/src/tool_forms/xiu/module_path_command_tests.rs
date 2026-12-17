// codechi:test rit
//! `module-path`'s operand refusals and its help through its command function, both answered before any server contact;
//! the other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server are the integration
//! tests in crates/tessera/tests/server/xiu_part_c.rs.

use super::module_path_command::module_path_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;

#[test]
fn zut_module_path_command_refuses_missing_and_extra_operands() {
    let cwd = TempDir::new("cli-xiu-module-path-refusals");
    let rows: [(&[&str], &str); 3] = [
        (&[], "error: missing required argument 'file'\n"),
        (&["src/a.rs"], "error: missing required argument 'language'\n"),
        (
            &["src/a.rs", "rust", "extra"],
            "error: too many arguments for 'module-path'. Expected 2 arguments but got 3.\n",
        ),
    ];
    for (words, want) in rows {
        let args: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = module_path_command(&args, &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(got, (1, String::new(), want.to_string()), "{words:?}");
    }
}

#[test]
fn zut_module_path_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-module-path-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = module_path_command(&["--help".to_string()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} module-path [options] <file> <language>\n\n\
         How other files name one file's items (same answer as the module_path MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
