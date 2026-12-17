// codechi:test zit
use super::vb_value_receiver;
use crate::vbnet::types::VbType;
use crate::vbnet::vb_test_support::fixture;

// Fork vbnet-receivers.ts:1486-1491: a value of a known type that is not `Object`; an outside or built-in type has no
// owners.
#[test]
fn zut_vb_value_receiver() {
    let ctx = fixture();
    let at = |name: &str| Some(VbType { name: name.into(), file: Some("Caller.vb".into()), line: Some(3), ..VbType::default() });
    for (case, t, expected) in [
        ("unknown", None, None),
        ("late-bound", at("Object"), None),
        ("project type", at("Win32"), Some(vec!["win32"])),
        ("built-in", at("Integer"), Some(vec![])),
        ("outside type", at("Color"), Some(vec![])),
    ] {
        let typed = t.as_ref().map(|t| t.name.clone());
        let got = vb_value_receiver(t, &ctx);
        if let Some(got) = &got {
            assert!(!got.through_type && !got.color_color && got.namespace.is_none(), "{case}");
            assert_eq!(got.typed.as_ref().map(|t| t.name.clone()), typed, "{case}");
        }
        let owners: Option<Vec<&str>> = got.as_ref().map(|g| g.owners.iter().map(|o| o.id.as_str()).collect());
        assert_eq!(owners, expected, "{case}");
    }
}
