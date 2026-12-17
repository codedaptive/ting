// codechi:test zit
// clack 1.3.0 output, piped
use super::{clack_note, Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn clack_note_unicode_matches_capture() {
    let mut out = Vec::new();
    clack_note("Error breakdown", "3 files failed to parse\n12 files could not be read", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, concat!(
        "│\n",
        "◇  Error breakdown ────────────╮\n",
        "│                              │\n",
        "│  3 files failed to parse     │\n",
        "│  12 files could not be read  │\n",
        "│                              │\n",
        "├──────────────────────────────╯\n",
    ).as_bytes());
}

#[test]
fn clack_note_ascii_matches_capture() {
    let mut out = Vec::new();
    clack_note("Error breakdown", "3 files failed to parse\n12 files could not be read", &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(out, concat!(
        "|\n",
        "o  Error breakdown ------------+\n",
        "|                              |\n",
        "|  3 files failed to parse     |\n",
        "|  12 files could not be read  |\n",
        "|                              |\n",
        "+------------------------------+\n",
    ).as_bytes());
}

#[test]
fn clack_note_color_matches_capture_with_palette_reset() {
    let mut out = Vec::new();
    let glyphs = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    clack_note("Error breakdown", "3 files failed to parse\n12 files could not be read", &glyphs, &mut out).unwrap();
    assert_eq!(out, concat!(
        "\x1b[90m│\x1b[0m\n",
        "\x1b[32m◇\x1b[0m  Error breakdown \x1b[90m────────────╮\x1b[0m\n",
        "\x1b[90m│\x1b[0m                              \x1b[90m│\x1b[0m\n",
        "\x1b[90m│\x1b[0m  \x1b[2m3 files failed to parse\x1b[0m     \x1b[90m│\x1b[0m\n",
        "\x1b[90m│\x1b[0m  \x1b[2m12 files could not be read\x1b[0m  \x1b[90m│\x1b[0m\n",
        "\x1b[90m│\x1b[0m                              \x1b[90m│\x1b[0m\n",
        "\x1b[90m├──────────────────────────────╯\x1b[0m\n",
    ).as_bytes());
}

#[test]
fn clack_note_uses_character_width_when_title_is_widest() {
    let mut out = Vec::new();
    clack_note("éclair", "pie", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, concat!(
        "│\n",
        "◇  éclair ─╮\n",
        "│          │\n",
        "│  pie     │\n",
        "│          │\n",
        "├──────────╯\n",
    ).as_bytes());
}
