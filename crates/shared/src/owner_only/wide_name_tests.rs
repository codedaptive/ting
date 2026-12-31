use super::wide_name;
use std::path::Path;

#[test]
fn the_name_is_the_path_in_utf16_with_a_nul_at_the_end() {
    let rows: [(&str, &str, &[u16]); 4] = [
        ("empty", "", &[0]),
        ("one letter", "a", &[97, 0]),
        ("drive path", r"C:\x", &[67, 58, 92, 120, 0]),
        ("outside the BMP", "\u{1F600}", &[0xD83D, 0xDE00, 0]),
    ];
    for (case, path, expected) in rows {
        assert_eq!(wide_name(Path::new(path)), expected, "{case}");
    }
}
