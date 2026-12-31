// codechi:test zut
use super::*;
#[test]
fn snippets_use_original_source_and_a_utf16_display_cap() {
    assert_eq!(
        boundary_snippet("prior\n  t['save'](x);  \nnext", 10),
        "t['save'](x);"
    );
    let text = "é".repeat(130);
    let s = boundary_snippet(&text, 0);
    assert_eq!(s, format!("{}...", "é".repeat(117)));
}
