// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_owners_of;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1114-1123: none for an array or a built-in, null when ambiguous, else the owners.
#[test]
fn zut_vb_owners_of_declines_arrays_builtins_and_ambiguity() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("U.vb", "Public Class User\n    Public Sub Run()\n    End Sub\nEnd Class\n");
    for n in [
        vb("user", NodeKind::Class, "User", "User", "U.vb", 1, 4),
        vb("alpha_helper", NodeKind::Class, "Helper", "Alpha::Helper", "H.vb", 1, 2),
        vb("beta_helper", NodeKind::Class, "Helper", "Beta::Helper", "H.vb", 3, 4),
        vb("solo", NodeKind::Class, "Solo", "Solo", "H.vb", 5, 6),
        vb("integer", NodeKind::Class, "Integer", "Integer", "H.vb", 7, 8),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&str, bool, Option<&[&str]>); 4] = [
        ("Solo", true, Some(&[])),
        ("Integer", false, Some(&[])),
        ("Helper", false, None),
        ("Solo", false, Some(&["solo"])),
    ];
    for (name, array, want) in rows {
        let t = VbType {
            name: name.to_string(),
            array,
            file: Some("U.vb".to_string()),
            line: Some(2),
            ..VbType::default()
        };
        let got: Option<Vec<String>> = vb_owners_of(&t, &ctx).map(|o| o.into_iter().map(|n| n.id).collect());
        assert_eq!(got.as_deref(), want.map(|w| w.iter().map(|s| s.to_string()).collect::<Vec<_>>()).as_deref(), "{name} {array}");
    }
}
