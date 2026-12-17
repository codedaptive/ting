// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_module_members_named;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:510-517: members of Modules only, the reference's own file first.
#[test]
fn zut_vb_module_members_named_lists_module_members() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("N.vb", "Public Module Tools\n    Sub Log()\n    End Sub\nEnd Module\nPublic Class Outer\n    Sub Log()\n    End Sub\nEnd Class\n");
    ctx.add_file("M.vb", "Friend Module Util\n    Sub LOG()\n    End Sub\nEnd Module\n");
    for n in [
        vb("tools", NodeKind::Class, "Tools", "Tools", "N.vb", 1, 4),
        vb("tools_log", NodeKind::Method, "Log", "Tools::Log", "N.vb", 2, 3),
        vb("outer", NodeKind::Class, "Outer", "Outer", "N.vb", 5, 8),
        vb("outer_log", NodeKind::Method, "Log", "Outer::Log", "N.vb", 6, 7),
        vb("loose_log", NodeKind::Method, "Log", "Log", "N.vb", 9, 9),
        vb("util", NodeKind::Class, "Util", "Util", "M.vb", 1, 4),
        vb("util_log", NodeKind::Method, "LOG", "Util::LOG", "M.vb", 2, 3),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&str, &str, &[&str]); 3] = [
        ("log", "M.vb", &["util_log", "tools_log"]),
        ("Log", "N.vb", &["tools_log", "util_log"]),
        ("Missing", "N.vb", &[]),
    ];
    for (name, file, want) in rows {
        let got = vb_module_members_named(name, &reference("caller", name, file, 1), &ctx);
        assert_eq!(got.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), want, "{name} {file}");
    }
}
