// clack 1.3.0 output, piped
use cli_support_terminal::{clack_note, UNICODE_GLYPHS};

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
