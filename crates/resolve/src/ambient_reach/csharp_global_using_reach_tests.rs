// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_csharp_global_using() {
    let rows = [
        ("global namespace using", "global using App.Models;\n", vec!["User"]),
        ("global static using", "global using static App.Models.User;\n", vec![]),
    ];
    for (name, old, names) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Globals.cs", "");
        let file = node("file", NodeKind::File, "Globals.cs", "Globals.cs", "Globals.cs", Language::Csharp, 1);
        ctx.add_node(file.clone());
        ctx.add_node(node("namespace", NodeKind::Namespace, "App.Models", "App.Models", "User.cs", Language::Csharp, 1));
        ctx.add_node(node("User", NodeKind::Class, "User", "App.Models::User", "User.cs", Language::Csharp, 1));
        let got = ambient_reach(&ctx, "Globals.cs", &[file.clone()], &[file], Some(old));
        let expected: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(got.target_names, expected, "{name}: targets");
        assert_eq!(got.parked_keys, expected, "{name}: parked");
        assert!(got.unknown.is_empty(), "{name}: unknown");
    }
}
