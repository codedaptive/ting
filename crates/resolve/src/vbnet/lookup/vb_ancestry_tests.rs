// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_ancestry;
use ::resolve_base::context::MemoryContext;
use ::shared::{Node, NodeKind};

/// Generic bases, an `Implements`, an ambiguous base and a cycle.
fn fixture() -> (MemoryContext, Vec<Node>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "Public Class Checker(Of T)\n    Inherits Root(Of T)\nEnd Class\nPublic Class Root(Of U)\nEnd Class\nPublic Class SiteChecker\n    Inherits Checker(Of SiteSettings)\n    Implements IThing\nEnd Class\nPublic Interface IThing\nEnd Interface\nPublic Class SiteSettings\nEnd Class\nPublic Class Odd\n    Inherits Helper\nEnd Class\nPublic Class Ping\n    Inherits Pong\nEnd Class\nPublic Class Pong\n    Inherits Ping\nEnd Class\n",
    );
    let nodes = vec![
        vb("checker", NodeKind::Class, "Checker", "Checker", "G.vb", 1, 3),
        vb("root", NodeKind::Class, "Root", "Root", "G.vb", 4, 5),
        vb("sitechecker", NodeKind::Class, "SiteChecker", "SiteChecker", "G.vb", 6, 9),
        vb("ithing", NodeKind::Interface, "IThing", "IThing", "G.vb", 10, 11),
        vb("sitesettings", NodeKind::Class, "SiteSettings", "SiteSettings", "G.vb", 12, 13),
        vb("odd", NodeKind::Class, "Odd", "Odd", "G.vb", 14, 16),
        vb("ping", NodeKind::Class, "Ping", "Ping", "G.vb", 17, 19),
        vb("pong", NodeKind::Class, "Pong", "Pong", "G.vb", 20, 22),
        vb("alpha_helper", NodeKind::Class, "Helper", "Alpha::Helper", "H.vb", 1, 2),
        vb("beta_helper", NodeKind::Class, "Helper", "Beta::Helper", "H.vb", 3, 4),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    (ctx, nodes)
}

// Fork vbnet-receivers.ts:554-602: breadth first with type arguments carried down; `Implements`, an ambiguous base
// and a type seen before skipped.
#[test]
fn zut_vb_ancestry_carries_type_arguments() {
    let (ctx, nodes) = fixture();
    let rows: [(&str, &[&str]); 4] = [
        ("sitechecker", &["sitechecker", "checker t=SiteSettings", "root u=SiteSettings"]),
        ("checker", &["checker", "root u=T"]),
        ("odd", &["odd"]),
        ("ping", &["ping", "pong"]),
    ];
    for (id, want) in rows {
        let Some(t) = nodes.iter().find(|n| n.id == id) else {
            panic!("no node {id}");
        };
        let got: Vec<String> = vb_ancestry(t, &ctx)
            .iter()
            .map(|a| {
                let mut args: Vec<String> = a.args.iter().map(|(p, v)| format!(" {p}={}", v.name)).collect();
                args.sort();
                format!("{}{}", a.node.id, args.concat())
            })
            .collect();
        assert_eq!(got, want, "{id}");
    }
}
