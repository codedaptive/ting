// codechi:test zut
use std::io::{self, Write};

use super::write_program_help::write_program_help;

#[test]
fn zut_writes_the_program_help_and_answers_zero() {
    let mut out = Vec::new();
    assert_eq!(write_program_help(&mut out), 0);
    assert_eq!(String::from_utf8(out).unwrap(), ::cli_support::program_help());
}

#[test]
fn zut_the_help_names_the_program_and_its_commands() {
    // Literal checks, so an empty or swapped text fails even if program_help itself changed shape.
    let mut out = Vec::new();
    write_program_help(&mut out);
    let text = String::from_utf8(out).unwrap();
    assert!(!text.is_empty());
    for command in ["init [options] [path]", "explore [options] <query...>", "affected [options] [files...]"] {
        assert!(text.contains(command), "program help lacks {command}: {text}");
    }
}

struct Refusing;

impl Write for Refusing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("closed"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn zut_a_refused_write_answers_one() {
    assert_eq!(write_program_help(&mut Refusing), 1);
}
