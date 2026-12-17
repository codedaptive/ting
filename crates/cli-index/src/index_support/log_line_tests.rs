// codechi:test rit
use super::{log_line, LogStyle};
use ::cli_support::{ClackLevel, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn plain_levels_use_unpainted_glyphs_in_each_alphabet() {
    for (level, ascii, unicode) in [
        (ClackLevel::Success, "[OK] text\n", "✓ text\n"),
        (ClackLevel::Info, "[i] text\n", "ℹ text\n"),
        (ClackLevel::Warn, "[!] text\n", "⚠ text\n"),
        (ClackLevel::Error, "[ERR] text\n", "✗ text\n"),
        (ClackLevel::Message, "text\n", "text\n"),
    ] {
        for (g, expected) in [(&ASCII_GLYPHS, ascii), (&UNICODE_GLYPHS, unicode)] {
            let mut out = Vec::new();
            log_line(LogStyle::Plain, level, "text", g, &mut out).unwrap();
            assert_eq!(out, expected.as_bytes());
        }
    }
}

#[test]
fn clack_levels_use_framed_symbols_in_each_alphabet() {
    for (level, ascii, unicode) in [
        (ClackLevel::Success, "|\n*  text\n", "│\n◆  text\n"),
        (ClackLevel::Info, "|\n•  text\n", "│\n●  text\n"),
        (ClackLevel::Warn, "|\n!  text\n", "│\n▲  text\n"),
        (ClackLevel::Error, "|\nx  text\n", "│\n■  text\n"),
        (ClackLevel::Message, "|\n|  text\n", "│\n│  text\n"),
    ] {
        for (g, expected) in [(&ASCII_GLYPHS, ascii), (&UNICODE_GLYPHS, unicode)] {
            let mut out = Vec::new();
            log_line(LogStyle::Clack, level, "text", g, &mut out).unwrap();
            assert_eq!(out, expected.as_bytes());
        }
    }
}
