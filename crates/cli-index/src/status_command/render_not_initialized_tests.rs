// codechi:test rit
use super::render_not_initialized::render_not_initialized;
use cli_support::{Glyphs, PLAIN_COLORS, UNICODE_GLYPHS};
use shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn missing_index_text_has_title_and_guidance() {
    let mut out = Vec::new();
    let g = Glyphs { colors: PLAIN_COLORS, ..UNICODE_GLYPHS };
    render_not_initialized(Path::new("/repo"), Path::new("/repo/.ccting"), false, &g, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("\nTing Status\n\nℹ Project: /repo\n⚠ Not initialized\nℹ Run \"{PROGRAM_NAME} init\" to initialize\n"));
}

#[test]
fn missing_index_json_has_only_ordered_fields_and_newline() {
    let mut out = Vec::new();
    let g = Glyphs { colors: PLAIN_COLORS, ..UNICODE_GLYPHS };
    render_not_initialized(Path::new("/repo"), Path::new("/repo/.ccting"), true, &g, &mut out).unwrap();
    let expected = format!(
        "{{\"initialized\":false,\"version\":\"{}\",\"projectPath\":\"/repo\",\"indexPath\":\"/repo/.ccting\",\"lastIndexed\":null}}\n",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(String::from_utf8(out).unwrap(), expected);
}
