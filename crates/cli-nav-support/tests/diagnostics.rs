use cli_nav_support::{nav_command_help, nav_error};
use cli_support_terminal::{Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn diagnostics_paint_only_the_glyph_and_always_fail() {
    let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    for (glyphs, expected) in [
        (ASCII_GLYPHS, "[ERR] bad path\n"),
        (UNICODE_GLYPHS, "✗ bad path\n"),
        (painted, "\x1b[31m✗\x1b[0m bad path\n"),
    ] {
        let mut out = Vec::new();
        assert_eq!(nav_error(&glyphs, &mut out, "bad path"), 1);
        assert_eq!(out, expected.as_bytes());
    }
    assert_eq!(nav_error(&painted, &mut &mut [][..], "bad path"), 1);
}

#[test]
fn navigation_help_uses_each_commands_operand_and_defaults() {
    for (name, operand, detail) in [
        ("node", " [name]", "--symbols-only"),
        ("files", "", "(default: \"tree\")"),
        ("callers", " <symbol>", "that call a specific symbol"),
        ("callees", " <symbol>", "called by a specific symbol"),
        ("impact", " <symbol>", "(default: \"2\")"),
        ("query", " <search>", "(default: \"10\")"),
    ] {
        let help = nav_command_help(name);
        assert!(help.starts_with(&format!("Usage: {} {name} [options]{operand}\n\n", shared::PROGRAM_NAME)));
        assert!(help.contains(detail));
        assert!(help.ends_with("display help for command\n"));
    }
    assert_eq!(nav_command_help("unknown"), "");
}
