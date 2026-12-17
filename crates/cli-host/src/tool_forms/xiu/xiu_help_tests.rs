// codechi:test rit
//! `xiu_help` for a command with no program-help row, and a failed write; each Xiu command's own help is its
//! `zut_<command>_command_prints_help`.

use super::xiu_help::xiu_help;
use shared::PROGRAM_NAME;
use std::io::{self, Write};

/// A writer whose every write fails with "out is closed".
struct FailingOut;

impl Write for FailingOut {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("out is closed"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn zut_xiu_help() {
    let help = format!(
        "Usage: {PROGRAM_NAME} nope [options]\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    let rows: [(&str, bool, (i32, String, &str)); 2] = [
        ("unknown command", false, (0, help, "")),
        ("failed write", true, (1, String::new(), "✗ nope failed: out is closed\n")),
    ];
    for (case, failing, want) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = if failing {
            xiu_help("nope", &mut FailingOut, &mut err)
        } else {
            xiu_help("nope", &mut out, &mut err)
        };
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!((got.0, got.1, got.2.as_str()), want, "{case}");
    }
}
