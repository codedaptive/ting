// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_types_named_at;
use crate::vbnet::source::VB_TYPE_KINDS;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

/// Types of one name in different places: nested in a class, in namespaces, inherited, imported, partial.
fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "App.vb",
        "Imports Tools\nImports Rc = Win32.RECT\nPublic Class App\n    Public Sub Run()\n    End Sub\nEnd Class\n",
    );
    ctx.add_file(
        "W.vb",
        "Public Class Win32\n    Public Structure RECT\n    End Structure\n    Public Structure POINT\n    End Structure\nEnd Class\nPublic Structure RECT\nEnd Structure\n",
    );
    ctx.add_file("O.vb", "Public Class Outer\n    Public Class Inner\n    End Class\n    Public Sub Run()\n    End Sub\nEnd Class\n");
    ctx.add_file(
        "E.vb",
        "Public Class VideoEncoder\n    Public Class MenuList\n    End Class\nEnd Class\nPublic Class Encoder\n    Inherits VideoEncoder\n    Public Sub Run()\n    End Sub\nEnd Class\n",
    );
    ctx.add_file("A.vb", "Partial Public Class Part\nEnd Class\n");
    ctx.add_file("B.vb", "Partial Public Class Part\nEnd Class\n");
    for n in [
        vb("app", NodeKind::Class, "App", "App", "App.vb", 3, 6),
        vb("win32", NodeKind::Class, "Win32", "Win32", "W.vb", 1, 6),
        vb("win32_rect", NodeKind::Struct, "RECT", "Win32::RECT", "W.vb", 2, 3),
        vb("win32_point", NodeKind::Struct, "POINT", "Win32::POINT", "W.vb", 4, 5),
        vb("rect", NodeKind::Struct, "RECT", "RECT", "W.vb", 7, 8),
        vb("outer", NodeKind::Class, "Outer", "Outer", "O.vb", 1, 6),
        vb("inner", NodeKind::Class, "Inner", "Outer::Inner", "O.vb", 2, 3),
        vb("pinterest", NodeKind::Namespace, "Pinterest", "Pinterest", "N.vb", 1, 8),
        vb("p_settings", NodeKind::Class, "SiteSettings", "Pinterest::SiteSettings", "N.vb", 2, 3),
        vb("userdata", NodeKind::Class, "UserData", "Pinterest::UserData", "N.vb", 4, 7),
        vb("bluesky", NodeKind::Namespace, "Bluesky", "Bluesky", "N.vb", 9, 12),
        vb("b_settings", NodeKind::Class, "SiteSettings", "Bluesky::SiteSettings", "N.vb", 10, 11),
        vb("videoencoder", NodeKind::Class, "VideoEncoder", "VideoEncoder", "E.vb", 1, 4),
        vb("menulist", NodeKind::Class, "MenuList", "VideoEncoder::MenuList", "E.vb", 2, 3),
        vb("encoder", NodeKind::Class, "Encoder", "Encoder", "E.vb", 5, 9),
        vb("alpha_helper", NodeKind::Class, "Helper", "Alpha::Helper", "H.vb", 1, 2),
        vb("beta_helper", NodeKind::Class, "Helper", "Beta::Helper", "H.vb", 3, 4),
        vb("tools_gauge", NodeKind::Class, "Gauge", "Tools::Gauge", "H.vb", 5, 6),
        vb("other_gauge", NodeKind::Class, "Gauge", "Other::Gauge", "H.vb", 7, 8),
        vb("part_a", NodeKind::Class, "Part", "Part", "A.vb", 1, 2),
        vb("part_b", NodeKind::Class, "Part", "Part", "B.vb", 1, 2),
    ] {
        ctx.add_node(n);
    }
    ctx
}

// Fork vbnet-receivers.ts:786-855: the tiers in order, the written file's owners first, ambiguous on two types.
#[test]
fn zut_vb_types_named_at_follows_the_tiers() {
    let ctx = fixture();
    let rows: [(&str, &[&str], Option<(&str, u32)>, &[&str], bool); 12] = [
        // Nested in the site's own class.
        ("Inner", &[], Some(("O.vb", 4)), &["inner"], false),
        // The site's namespace's, not another namespace's of the same name.
        ("SiteSettings", &[], Some(("N.vb", 5)), &["p_settings"], false),
        // A written qualifier picks the nested one.
        ("RECT", &["win32"], Some(("App.vb", 4)), &["win32_rect"], false),
        // Bare, the top-level one, whose container prefixes every site.
        ("RECT", &[], Some(("App.vb", 4)), &["rect"], false),
        // An import alias spelled out.
        ("Rc", &[], Some(("App.vb", 4)), &["win32_rect"], false),
        // A class's nested type is not named bare from an unrelated class.
        ("POINT", &[], Some(("App.vb", 4)), &[], false),
        ("Inner", &[], Some(("App.vb", 4)), &[], false),
        // Nested in a class the site's type inherits.
        ("MenuList", &[], Some(("E.vb", 7)), &["menulist"], false),
        // In a namespace the file imports.
        ("Gauge", &[], Some(("App.vb", 4)), &["tools_gauge"], false),
        // Two different types left.
        ("Helper", &[], Some(("App.vb", 4)), &["alpha_helper", "beta_helper"], true),
        // One type's partial parts are one type; the written file's first.
        ("Part", &[], Some(("B.vb", 1)), &["part_b", "part_a"], false),
        // No site: every candidate, never ambiguous.
        ("Helper", &[], None, &["alpha_helper", "beta_helper"], false),
    ];
    for (name, qualifier, site, want, ambiguous) in rows {
        let written = VbType {
            name: name.to_string(),
            qualifier: (!qualifier.is_empty()).then(|| qualifier.iter().map(|s| s.to_string()).collect()),
            file: site.map(|(f, _)| f.to_string()),
            line: site.map(|(_, l)| l),
            ..VbType::default()
        };
        let got = vb_types_named_at(&written, &ctx, &VB_TYPE_KINDS);
        let ids: Vec<&str> = got.owners.iter().map(|n| n.id.as_str()).collect();
        assert_eq!((ids.as_slice(), got.ambiguous), (want, ambiguous), "{qualifier:?} {name} at {site:?}");
    }
}
