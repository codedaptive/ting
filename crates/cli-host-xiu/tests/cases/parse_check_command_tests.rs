//! `parse-check`'s refusals and its help through its command function, answered before any server contact: a
//! missing operand and the help before stdin is read, and a failed stdin read. Its answers through the server are the
//! integration test `zit_xiu_parse_check_reports_stdin_content` in crates/tessera/tests/cli/xiu_commands.rs.

use cli_host_xiu::parse_check_command;
use cli_support_terminal::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;
use std::io::{self, Read};

/// A stdin whose every read fails with "stdin is closed".
struct FailingStdin;

impl Read for FailingStdin {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("stdin is closed"))
    }
}

#[test]
fn zut_parse_check_command() {
    let cwd = TempDir::new("cli-xiu-parse-check-refusals");
    let rows: [(&[&str], (i32, &str, &str)); 2] = [
        (&[], (1, "", "error: missing required argument 'path'\n")),
        (&["a.rs"], (1, "", "✗ cannot read stdin: stdin is closed\n")),
    ];
    for (words, want) in rows {
        let args: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = parse_check_command(&cli_request_fake::no_contact(), &args, &cwd.path, &ASCII_GLYPHS, &mut FailingStdin, &mut out, &mut err);
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!((got.0, got.1.as_str(), got.2.as_str()), want, "{words:?}");
    }
}

/// The help is written before stdin is read: a read of `FailingStdin` would fail the command.
#[test]
fn zut_parse_check_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-parse-check-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = ["--help".to_string()];
    let code = parse_check_command(&cli_request_fake::no_contact(), &args, &cwd.path, &ASCII_GLYPHS, &mut FailingStdin, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} parse-check [options] <path>\n\n\
         Check whether the text on stdin parses as the given file, and where each error\n\
         is (same answer as the parse_check MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
