// codechi:test zut
use super::vb_code;

// Fork vbnet-receivers.ts:176-198.
#[test]
fn zut_vb_code_drops_comments_and_empties_literals() {
    let rows = [
        ("Dim x = 1", "Dim x = 1"),
        ("x = \"a'b\" ' note", "x = \"\" "),
        ("s = \"say \"\"hi\"\"\" & t", "s = \"\" & t"),
        ("y = 2 \u{2018} note", "y = 2 "),
        ("z = 3 \u{2019} note", "z = 3 "),
        ("a = 1\r", "a = 1"),
        ("q = \"open", "q = \"\""),
    ];
    for (line, want) in rows {
        assert_eq!(vb_code(line), want, "{line:?}");
    }
}
