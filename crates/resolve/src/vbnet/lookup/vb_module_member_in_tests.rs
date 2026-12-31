// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_module_member_in;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:927-932: a value or method of a Module declared directly in the namespace.
#[test]
fn zut_vb_module_member_in_reads_through_the_namespace() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "M.vb",
        "Namespace Assets\n    Public Module Images\n        Public Logo As Integer\n        Public Sub Draw()\n        End Sub\n        Public Class Nested\n        End Class\n    End Module\nEnd Namespace\n",
    );
    for n in [
        vb("images", NodeKind::Class, "Images", "Assets::Images", "M.vb", 2, 8),
        vb("logo", NodeKind::Field, "Logo", "Assets::Images::Logo", "M.vb", 3, 3),
        vb("draw", NodeKind::Method, "Draw", "Assets::Images::Draw", "M.vb", 4, 5),
        vb("nested", NodeKind::Class, "Nested", "Assets::Images::Nested", "M.vb", 6, 7),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&[&str], &str, Option<&str>); 4] = [
        (&["assets"], "logo", Some("logo")),
        (&["assets"], "Draw", Some("draw")),
        (&["assets"], "Nested", None),
        (&["other"], "Logo", None),
    ];
    for (ns, name, want) in rows {
        let ns: Vec<String> = ns.iter().map(|s| s.to_string()).collect();
        let got = vb_module_member_in(&ns, name, &reference("caller", name, "X.vb", 1), &ctx);
        assert_eq!(got.map(|n| n.id).as_deref(), want, "{ns:?} {name}");
    }
}
