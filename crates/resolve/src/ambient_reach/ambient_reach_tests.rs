// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_entry_cases() {
    let rows = [
        ("no nodes", "empty.py", Language::Python, false, false, None, "", BTreeSet::new()),
        ("existing python without old text", "app/x.py", Language::Python, true, true, None, "", BTreeSet::from([Language::Python])),
        ("test python without old text", "tests/test_x.py", Language::Python, true, true, None, "", BTreeSet::from([Language::Python])),
        ("conftest without old text", "conftest.py", Language::Python, true, true, None, "", BTreeSet::from([Language::Python])),
        ("C header without old text", "include/a.h", Language::C, true, true, None, "", BTreeSet::from([Language::C, Language::Cpp])),
        ("C source without old text", "src/a.c", Language::C, true, true, None, "", BTreeSet::from([Language::C, Language::Cpp])),
        ("deleted python without old text", "deleted.py", Language::Python, true, false, None, "", BTreeSet::from([Language::Python])),
        ("new python without old text", "new.py", Language::Python, false, true, None, "", BTreeSet::new()),
        ("go dot import", "main.go", Language::Go, true, true, Some("package main\n"), "package main\nimport . \"example.com/app/store\"\n", BTreeSet::new()),
        ("go without old text", "main.go", Language::Go, true, true, None, "package main\n", BTreeSet::new()),
        ("rust without old text", "lib.rs", Language::Rust, true, true, None, "", BTreeSet::new()),
    ];
    for (name, path, language, existed, exists, old_text, new_text, unknown) in rows {
        let file = node(path, NodeKind::File, path, path, path, language, 1);
        let before = if existed { vec![file.clone()] } else { vec![] };
        let after = if exists { vec![file] } else { vec![] };
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, new_text);
        for n in &after { ctx.add_node(n.clone()); }
        let got = ambient_reach(&ctx, path, &before, &after, old_text);
        assert_eq!(got.target_names, BTreeSet::new(), "{name}: targets");
        assert_eq!(got.parked_keys, BTreeSet::new(), "{name}: parked");
        assert_eq!(got.unknown, unknown, "{name}: unknown");
    }
}
