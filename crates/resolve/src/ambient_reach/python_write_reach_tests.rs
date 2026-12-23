// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_python_writes() {
    let rows = [
        ("external constructor", "loader.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerA()\n", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerB()\n", vec!["base", "first", "second"], false),
        ("own module constructor", "mod.py", "from classes import HandlerA, HandlerB\nhost = HandlerA()\n", "from classes import HandlerA, HandlerB\nhost = HandlerB()\n", vec!["base", "first", "second"], false),
        ("unknown constructor", "loader.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerA()\n", "import mod\nfrom classes import HandlerA, HandlerB\nfrom classes import make\nmod.host = make()\n", vec![], true),
        ("dict item", "loader.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.__dict__['host'] = HandlerA()\n", "import mod\nfrom classes import HandlerA, HandlerB\nmod.__dict__['host'] = HandlerB()\n", vec![], true),
        ("dict update", "loader.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.__dict__.update(host=HandlerA())\n", "import mod\nfrom classes import HandlerA, HandlerB\nmod.__dict__.update(host=HandlerB())\n", vec![], true),
        ("test file", "tests/test_x.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerA()\n", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerB()\n", vec![], false),
        ("conftest", "conftest.py", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerA()\n", "import mod\nfrom classes import HandlerA, HandlerB\nmod.host = HandlerB()\n", vec![], false),
    ];
    for (name, path, old, new, names, unknown) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, new);
        if path != "mod.py" { ctx.add_file("mod.py", "host = None\n"); }
        ctx.add_file("classes.py", "class Base:\n    def base(self): pass\n\nclass HandlerA(Base):\n    def first(self): pass\n\nclass HandlerB:\n    def second(self): pass\n\ndef make():\n    return HandlerB()\n");
        let file = node(path, NodeKind::File, path.rsplit('/').next().unwrap(), path, path, Language::Python, 1);
        let host = node("host", NodeKind::Variable, "host", "host", "mod.py", Language::Python, if path == "mod.py" { 2 } else { 1 });
        let mut class_a = node("a", NodeKind::Class, "HandlerA", "HandlerA", "classes.py", Language::Python, 4);
        class_a.end_line = 5;
        let mut class_b = node("b", NodeKind::Class, "HandlerB", "HandlerB", "classes.py", Language::Python, 7);
        class_b.end_line = 8;
        let mut base = node("base-class", NodeKind::Class, "Base", "Base", "classes.py", Language::Python, 1);
        base.end_line = 2;
        for mut n in [file.clone(), host.clone(), class_a, class_b, base,
            node("classes.py", NodeKind::File, "classes.py", "classes.py", "classes.py", Language::Python, 1),
            node("make", NodeKind::Function, "make", "make", "classes.py", Language::Python, 10),
            node("first", NodeKind::Method, "first", "HandlerA::first", "classes.py", Language::Python, 5),
            node("second", NodeKind::Method, "second", "HandlerB::second", "classes.py", Language::Python, 8),
            node("base", NodeKind::Method, "base", "Base::base", "classes.py", Language::Python, 2)] {
            if n.kind == NodeKind::Method { n.end_line = n.start_line; }
            if n.id == "make" { n.end_line = 11; }
            ctx.add_node(n);
        }
        if path != "mod.py" { ctx.add_node(node("mod.py", NodeKind::File, "mod.py", "mod.py", "mod.py", Language::Python, 1)); }
        let mut path_nodes = vec![file];
        if path == "mod.py" { path_nodes.push(host); }
        let got = ambient_reach(&ctx, path, &path_nodes, &path_nodes, Some(old));
        let expected: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(got.target_names, expected, "{name}: targets");
        assert_eq!(got.parked_keys, expected, "{name}: parked");
        assert_eq!(got.unknown, if unknown { [Language::Python].into_iter().collect() } else { BTreeSet::new() }, "{name}: unknown");
    }
}
