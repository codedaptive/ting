//! `write_program_help`: the program help, as `--help`, `-h` and a bare `help` print it.

use std::io::Write;

/// Writes `cli_support_help::program_help()` to `out` as it is (the text already ends in its newline) and answers the
/// exit code: 0, or 1 when `out` refuses the write.
pub fn write_program_help(out: &mut dyn Write) -> i32 {
    match out.write_all(::cli_support_help::program_help().as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}
