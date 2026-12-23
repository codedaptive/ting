// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_python_fixtures() {
    let rows = [
        ("conftest fixture", "conftest.py", "import pytest\nfrom models import Database, Cache\n@pytest.fixture\ndef db():\n    return Database()\n", "import pytest\nfrom models import Database, Cache\n@pytest.fixture\ndef db():\n    return Cache()\n", vec!["query", "flush"]),
        ("plain function", "service.py", "from models import Database, Cache\ndef db():\n    return Database()\n", "from models import Database, Cache\ndef db():\n    return Cache()\n", vec![]),
    ];
    for (name, path, old, new, names) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, new);
        ctx.add_file("models.py", "class Database:\n    def query(self): pass\n\nclass Cache:\n    def flush(self): pass\n");
        let file = node(path, NodeKind::File, path, path, path, Language::Python, 1);
        let mut function = node("db", NodeKind::Function, "db", "db", path, Language::Python, if path == "conftest.py" { 4 } else { 2 });
        function.end_line = function.start_line + 1;
        let mut database = node("Database", NodeKind::Class, "Database", "Database", "models.py", Language::Python, 1);
        database.end_line = 2;
        let mut cache = node("Cache", NodeKind::Class, "Cache", "Cache", "models.py", Language::Python, 4);
        cache.end_line = 5;
        for mut n in [file.clone(), function.clone(), database, cache,
            node("models.py", NodeKind::File, "models.py", "models.py", "models.py", Language::Python, 1),
            node("query", NodeKind::Method, "query", "Database::query", "models.py", Language::Python, 2),
            node("flush", NodeKind::Method, "flush", "Cache::flush", "models.py", Language::Python, 5)] {
            if n.kind == NodeKind::Method { n.end_line = n.start_line; }
            ctx.add_node(n);
        }
        let nodes = [file, function];
        let got = ambient_reach(&ctx, path, &nodes, &nodes, Some(old));
        let expected: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(got.target_names, expected, "{name}: targets");
        assert_eq!(got.parked_keys, expected, "{name}: parked");
        assert!(got.unknown.is_empty(), "{name}: unknown");
    }
}
