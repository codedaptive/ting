// codechi:test zut
use super::warn_rebuild_in_progress;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};

const PLAIN: &str = "⚠ An index rebuild (";
const PAINTED: &str = "\x1b[33m⚠\x1b[0m An index rebuild (";
const TAIL: &str = " index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n";

#[test]
fn zut_warn_rebuild_in_progress_paints_only_the_glyph_when_requested() {
    let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    for (case, rebuilding, glyphs, start) in [
        ("plain", true, &UNICODE_GLYPHS, Some(PLAIN)),
        ("painted", true, &painted, Some(PAINTED)),
        ("no warning", false, &UNICODE_GLYPHS, None),
    ] {
        let mut err = Vec::new();
        warn_rebuild_in_progress(rebuilding, glyphs, &mut err).unwrap();
        let written = String::from_utf8(err).unwrap();
        match start {
            None => assert_eq!(written, "", "{case}"),
            Some(start) => assert!(written.starts_with(start) && written.ends_with(TAIL), "{case}: {written:?}"),
        }
    }
}
