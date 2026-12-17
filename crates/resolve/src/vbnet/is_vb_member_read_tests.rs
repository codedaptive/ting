// codechi:test zit
use super::is_vb_member_read;
use super::vb_test_support::reference;
use ::shared::{EdgeKind, Language};

// Fork vbnet-receivers.ts:1447-1450: VB.NET, `references`, a member path.
#[test]
fn zut_is_vb_member_read() {
    for (name, kind, language, expected) in [
        ("Win32.SWP_NOSIZE", EdgeKind::References, Language::Vbnet, true),
        ("Me._h.Title", EdgeKind::References, Language::Vbnet, true),
        ("Win32.SWP_NOSIZE", EdgeKind::Calls, Language::Vbnet, false),
        ("Win32.SWP_NOSIZE", EdgeKind::References, Language::Python, false),
        ("Win32", EdgeKind::References, Language::Vbnet, false),
    ] {
        let mut r = reference("move", name, "Caller.vb", 3);
        r.reference_kind = kind.into();
        r.language = language;
        assert_eq!(is_vb_member_read(&r), expected, "{name} {kind:?} {language:?}");
    }
}
