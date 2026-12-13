use super::python_path_loaded_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_path_loaded_call() {
    for (source, method, expected) in [
        (
            "def test():\n    spec = importlib.util.spec_from_file_location(\n        'x,)', ROOT / 'a/x.py')\n    loaded = importlib.util.module_from_spec(spec)\n    loaded.run()",
            "run",
            Some(Some("first")),
        ),
        (
            "s = spec_from_file_location('old', 'missing.py')\ns = spec_from_file_location('x', location=Path(__file__).with_name('x.py'))\nloaded = module_from_spec(s)\nloaded.run()",
            "run",
            Some(Some("other")),
        ),
        (
            "loaded = module_from_spec(\n    spec_from_file_location(name_for([1, 2]), 'a/x.py'))\nloaded.run()",
            "run",
            Some(Some("first")),
        ),
        ("# loaded = module_from_spec(spec_from_file_location('x', 'x.py'))\nloaded.run()", "run", None),
        ("loaded = module_from_spec(spec_from_file_location('x', 'a/x.py'))\nloaded.absent()", "absent", Some(None)),
        ("loaded = module_from_spec(spec_from_file_location('x', 'x.py'))\nloaded.run()", "run", Some(None)),
        ("loaded = module_from_spec(spec_from_file_location('x', path))\nloaded.run()", "run", Some(None)),
        ("loaded = module_from_spec(spec_from_file_location('x', 'missing.py'))\nloaded.run()", "run", Some(None)),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("b/test.py", source);
        for (id, kind, name, path, line) in [
            ("b", NodeKind::File, "x.py", "b/x.py", 1),
            ("a", NodeKind::File, "x.py", "a/x.py", 1),
            ("other", NodeKind::Class, "run", "b/x.py", 1),
            ("first", NodeKind::Function, "run", "a/x.py", 1),
            ("nested", NodeKind::Function, "run", "a/x.py", 2),
        ] {
            ctx.add_node(node(id, kind, name, name, path, Language::Python, line));
        }
        let r = uref(
            "caller", &format!("loaded.{method}"), ReferenceKind::Edge(EdgeKind::Calls),
            "b/test.py", Language::Python, u32::try_from(source.lines().count()).unwrap(),
        );
        let found = python_path_loaded_call("loaded", method, &r, &ctx);
        let actual = found.as_ref().map(|decision| decision.as_ref().map(|hit| {
            assert_eq!(hit.confidence, 0.9, "{source}");
            assert_eq!(hit.resolved_by, ResolvedBy::Import, "{source}");
            assert!(hit.also_targets.is_empty(), "{source}");
            hit.target_node_id.as_str()
        }));
        assert_eq!(actual, expected, "{source}");
    }
}
