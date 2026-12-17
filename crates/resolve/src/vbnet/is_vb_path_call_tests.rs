// codechi:test zit
use super::is_vb_path_call;
use super::vb_test_support::reference;
use ::shared::{EdgeKind, Language};

// Fork vbnet-receivers.ts:1452-1462: a VB.NET call through middle links, `{T}`, `Me`, `MyClass` or `MyBase`; not one
// through a bare name.
#[test]
fn zut_is_vb_path_call() {
    for (name, kind, language, expected) in [
        ("Me._h.Run", EdgeKind::Calls, Language::Vbnet, true),
        ("user.Settings.Run", EdgeKind::Calls, Language::Vbnet, true),
        ("{T}.Run", EdgeKind::Calls, Language::Vbnet, true),
        ("mybase.Run", EdgeKind::Calls, Language::Vbnet, true),
        ("x.Run", EdgeKind::Calls, Language::Vbnet, false),
        ("Me.Run", EdgeKind::References, Language::Vbnet, false),
        ("Me.Run", EdgeKind::Calls, Language::Csharp, false),
        ("Run", EdgeKind::Calls, Language::Vbnet, false),
    ] {
        let mut r = reference("move", name, "Caller.vb", 3);
        r.reference_kind = kind.into();
        r.language = language;
        assert_eq!(is_vb_path_call(&r), expected, "{name} {kind:?} {language:?}");
    }
}
