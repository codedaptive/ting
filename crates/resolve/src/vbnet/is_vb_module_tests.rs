// codechi:test rit
use super::is_vb_module;
use super::vb_test_support::vb;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:496-508 looks at the head line and the next two lines only.
#[test]
fn zut_module_keyword_within_three_line_window_is_recognized() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "<First>\n<Second>\nFriend Module Globals\nEnd Module\n",
    );
    ctx.add_node(vb(
        "module",
        NodeKind::Class,
        "Globals",
        "Globals",
        "G.vb",
        1,
        4,
    ));
    assert!(is_vb_module("Globals", &ctx));
}

// Fork vbnet-receivers.ts:496-508 does not look past its three-line window.
#[test]
fn zut_module_keyword_after_three_attributes_is_not_recognized() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "<First>\n<Second>\n<Third>\nFriend Module MySettingsProperty\nEnd Module\n",
    );
    ctx.add_node(vb(
        "module",
        NodeKind::Class,
        "MySettingsProperty",
        "MySettingsProperty",
        "G.vb",
        1,
        5,
    ));
    assert!(!is_vb_module("MySettingsProperty", &ctx));
}
