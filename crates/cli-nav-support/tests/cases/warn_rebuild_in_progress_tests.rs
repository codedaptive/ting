use cli_nav_support::warn_rebuild_in_progress;
use cli_support_terminal::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};

const PLAIN: &str = "⚠ An index rebuild (";
const PAINTED: &str = "\x1b[33m⚠\x1b[0m An index rebuild (";
const TAIL: &str = " index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n";

#[test]
fn only_a_rebuild_over_a_finished_index_warns() {
    let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    for (rebuilding, glyphs, expected) in [
        (false, &painted, ""),
        (true, &painted, PAINTED),
        (true, &UNICODE_GLYPHS, PLAIN),
    ] {
        let mut err = Vec::new();
        warn_rebuild_in_progress(rebuilding, glyphs, &mut err).unwrap();
        let text = String::from_utf8(err).unwrap();
        if rebuilding {
            assert_eq!(text, format!("{expected}\"ccting{TAIL}"));
        } else {
            assert!(text.is_empty());
        }
    }
}
