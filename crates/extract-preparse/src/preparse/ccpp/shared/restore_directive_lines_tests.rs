// codechi:test zut
use super::restore_directive_lines;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn copies_directive_lines_and_their_continuations_back() {
    let original = units("#define FMT_API FMT_VIS(\"d\") \\\r\n  MORE_X\nFMT_API int f();\n  # if X_Y\n");
    let blanked = units("#define         FMT_VIS(\"d\") \\\r\n        \n        int f();\n  # if    \n");
    let want = units("#define FMT_API FMT_VIS(\"d\") \\\r\n  MORE_X\n        int f();\n  # if X_Y\n");
    assert_eq!(restore_directive_lines(&original, &blanked), want);
}

#[test]
fn leaves_a_text_without_directives_or_changes_as_blanked() {
    assert_eq!(restore_directive_lines(&units("A_B x;"), &units("    x;")), units("    x;"));
    assert_eq!(restore_directive_lines(&units("#x"), &units("#x")), units("#x"));
}
