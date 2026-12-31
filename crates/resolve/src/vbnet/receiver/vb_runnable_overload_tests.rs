// codechi:test rit
use super::vb_runnable_overload;
use crate::vbnet::vb_test_support::{reference, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1626-1646: the overload that takes no arguments, never the reference's own member; the
// member itself when it has no other; none when the only one is the reference's own.
#[test]
fn zut_vb_runnable_overload() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "S.vb",
        "Public Class Store\n    Sub Load(path As String)\n    End Sub\n    Sub Load(Optional force As Boolean = False)\n    End Sub\n    Sub Save()\n    End Sub\nEnd Class\n",
    );
    let nodes = [
        vb("store", NodeKind::Class, "Store", "Store", "S.vb", 1, 8),
        vb("load_path", NodeKind::Method, "Load", "Store::Load", "S.vb", 2, 3),
        vb("load_force", NodeKind::Method, "Load", "Store::Load", "S.vb", 4, 5),
        vb("save", NodeKind::Method, "Save", "Store::Save", "S.vb", 6, 7),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    for (member, from, expected) in [
        (&nodes[1], "caller", Some("load_force")),
        (&nodes[2], "caller", Some("load_force")),
        (&nodes[1], "load_force", Some("load_path")),
        (&nodes[3], "caller", Some("save")),
        (&nodes[3], "save", None),
    ] {
        let got = vb_runnable_overload(member, &reference(from, "Store.Load", "S.vb", 9), &ctx);
        assert_eq!(got.as_ref().map(|n| n.id.as_str()), expected, "{} from {from}", member.id);
    }
}
