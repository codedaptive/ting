// codechi:test zut
use super::mask_sfc;

fn mask(text: &str) -> String {
    String::from_utf16_lossy(&mask_sfc(&text.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_scripts_styles_and_comments_keeping_newlines() {
    assert_eq!(mask("<p/><script>\na()</script >x"), "<p/>        \n             x");
    assert_eq!(mask("a<style lang=\"s\">b</style>c"), format!("a{}c", " ".repeat(25)));
    assert_eq!(mask("<!-- {{ c() }}\n-->d"), "              \n   d");
}

#[test]
fn keeps_offsets_after_non_ascii_text() {
    let text = "<!--é-->{{ f() }}";
    assert_eq!(mask(text).encode_utf16().count(), text.encode_utf16().count());
    assert!(mask(text).ends_with("{{ f() }}"));
}

#[test]
fn leaves_a_self_closing_script_or_style_as_written() {
    assert_eq!(mask("<script src=\"a.js\" />x<script>b</script>"), format!("<script src=\"a.js\" />x{}", " ".repeat(18)));
    assert_eq!(mask("<style />y<style>\nc\n</style>"), "<style />y       \n \n        ");
}
