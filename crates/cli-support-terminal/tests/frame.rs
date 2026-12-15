use cli_support_terminal::{clack_intro, clack_log, clack_outro, ClackLevel, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn terminal_frames_preserve_blank_lines_and_level_markers() {
    let mut out = Vec::new();
    clack_intro("start", &ASCII_GLYPHS, &mut out).unwrap();
    clack_log(ClackLevel::Info, "one\ntwo", &ASCII_GLYPHS, &mut out).unwrap();
    clack_outro("end", &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "T  start\n|\n•  one\n|  two\n|\n—  end\n\n");
    for (level, marker) in [
        (ClackLevel::Success, "◆"), (ClackLevel::Warn, "▲"), (ClackLevel::Error, "■"),
        (ClackLevel::Message, "│"), (ClackLevel::Info, "●"),
    ] {
        let mut out = Vec::new();
        clack_log(level, "", &UNICODE_GLYPHS, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), format!("│\n{marker}  \n"));
    }
}

#[test]
fn frame_writers_propagate_failed_writes() {
    let mut out = &mut [][..];
    assert!(clack_intro("start", &ASCII_GLYPHS, &mut out).is_err());
    assert!(clack_log(ClackLevel::Info, "", &ASCII_GLYPHS, &mut out).is_err());
    assert!(clack_outro("end", &ASCII_GLYPHS, &mut out).is_err());
}
