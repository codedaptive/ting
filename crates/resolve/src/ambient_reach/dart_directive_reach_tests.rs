// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_dart_directives() {
    let rows = [
        ("export", "lib.dart", "", "export 'src/a.dart';\n", vec!["Alpha"], false),
        ("part of", "part.dart", "class Beta {}\n", "part of 'main.dart';\nclass Beta {}\n", vec!["Beta"], true),
        ("library part", "main.dart", "", "part 'part.dart';\n", vec![], true),
        ("library name", "main.dart", "library a.b;\n", "library a.c;\n", vec![], true),
    ];
    for (name, path, old, new, names, unknown) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, new);
        if path != "main.dart" { ctx.add_file("main.dart", "part 'part.dart';\n"); }
        ctx.add_file("src/a.dart", "class Alpha {}\n");
        let file = node(path, NodeKind::File, path, path, path, Language::Dart, 1);
        let alpha = node("Alpha", NodeKind::Class, "Alpha", "Alpha", "src/a.dart", Language::Dart, 1);
        let beta = node("Beta", NodeKind::Class, "Beta", "Beta", "part.dart", Language::Dart, 2);
        for n in [file.clone(), alpha, beta.clone()] { ctx.add_node(n); }
        let mut nodes = vec![file];
        if path == "part.dart" { nodes.push(beta); }
        let got = ambient_reach(&ctx, path, &nodes, &nodes, Some(old));
        let expected: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(got.target_names, expected, "{name}: targets");
        assert_eq!(got.parked_keys, expected, "{name}: parked");
        assert_eq!(got.unknown, if unknown { [Language::Dart].into_iter().collect() } else { BTreeSet::new() }, "{name}: unknown");
    }
}
