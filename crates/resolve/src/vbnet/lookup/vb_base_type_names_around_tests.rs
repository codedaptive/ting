// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_base_type_names_around;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:757-784: the types around a line and what they inherit by name, five levels, no
// `Implements`.
#[test]
fn zut_vb_base_type_names_around_walks_inherits() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "E.vb",
        "Public Class Encoder\n    Inherits VideoEncoder\n    Implements IThing\n    Public Sub Run()\n    End Sub\nEnd Class\nPublic Class VideoEncoder\n    Inherits Root\nEnd Class\nPublic Class Root\nEnd Class\nPublic Interface IThing\nEnd Interface\n",
    );
    ctx.add_file(
        "D.vb",
        "Class A1\nInherits A2\nEnd Class\nClass A2\nInherits A3\nEnd Class\nClass A3\nInherits A4\nEnd Class\nClass A4\nInherits A5\nEnd Class\nClass A5\nInherits A6\nEnd Class\nClass A6\nInherits A1\nEnd Class\n",
    );
    for n in [
        vb("encoder", NodeKind::Class, "Encoder", "Encoder", "E.vb", 1, 6),
        vb("videoencoder", NodeKind::Class, "VideoEncoder", "VideoEncoder", "E.vb", 7, 9),
        vb("root", NodeKind::Class, "Root", "Root", "E.vb", 10, 11),
        vb("ithing", NodeKind::Interface, "IThing", "IThing", "E.vb", 12, 13),
    ] {
        ctx.add_node(n);
    }
    for i in 1..=6u32 {
        let name = format!("A{i}");
        ctx.add_node(vb(&name, NodeKind::Class, &name, &name, "D.vb", 3 * i - 2, 3 * i));
    }
    let rows: [(&str, u32, &[&str]); 4] = [
        ("E.vb", 4, &["encoder", "root", "videoencoder"]),
        ("E.vb", 12, &["ithing"]),
        ("E.vb", 20, &[]),
        ("D.vb", 1, &["a1", "a2", "a3", "a4", "a5"]),
    ];
    for (file, line, want) in rows {
        let mut got: Vec<String> = vb_base_type_names_around(file, line, &ctx).into_iter().collect();
        got.sort();
        assert_eq!(got, want, "{file}:{line}");
    }
}
