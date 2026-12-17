// codechi:test zut
use super::trim_config_string::trim_config_string;

#[test]
fn trims_the_ecmascript_spaces_but_not_next_line_or_zero_width_space() {
    for space in [
        "\t", "\n", "\u{b}", "\u{c}", "\r", " ", "\u{a0}", "\u{1680}", "\u{2000}", "\u{200a}",
        "\u{2028}", "\u{2029}", "\u{202f}", "\u{205f}", "\u{3000}", "\u{feff}",
    ] {
        assert_eq!(trim_config_string(&format!("{space}😀 {space}")), "😀", "{space:?}");
    }
    assert_eq!(trim_config_string(" \u{85}x\u{85} "), "\u{85}x\u{85}");
    assert_eq!(trim_config_string("\u{200b}x\u{200b}"), "\u{200b}x\u{200b}");
    assert_eq!(trim_config_string("\u{feff}\r\n"), "");
}
