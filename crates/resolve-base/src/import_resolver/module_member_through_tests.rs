use super::test_fixture::{project, python_decl};
use super::JsImportResolver;
use crate::driver::ImportStrategy;
use crate::test_support::uref;
use crate::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_rule_70_loaded_alias_uses_the_imported_module_member_route() {
    let source = r#"import importlib.util
first = importlib.util.spec_from_file_location(
    'alias,not_filename', ROOT / "share" /  # pieces continue
    'x.py',
)
second = importlib.util.spec_from_file_location('x', ROOT / 'bin/land_v55/x.py')
third = importlib.util.spec_from_file_location('x', Path(__file__).with_name("x.py"))
a = importlib.util.module_from_spec(
    first,
)
b = importlib.util.module_from_spec(second)
c = importlib.util.module_from_spec(third)
a.work()
b.work()
c.work()
first.work()
import x.py as dotted
dotted.work()
"#;
    let ctx = project(
        &[
            ("tests/main.py", source),
            ("pkg/share/x.py", "def work(): pass"),
            ("bin/land_v55/x.py", "def work(): pass"),
            ("tests/x.py", "def work(): pass"),
            ("x.py", "def work(): pass"),
        ],
        ["pkg/share/x.py", "bin/land_v55/x.py", "tests/x.py", "x.py"]
            .into_iter()
            .map(|file| python_decl(NodeKind::Function, "work", file, 1, "work"))
            .collect(),
    );
    let resolver = JsImportResolver::new();
    for (line, name, target) in [
        (13, "a.work", Some("work@pkg/share/x.py:1")),
        (14, "b.work", Some("work@bin/land_v55/x.py:1")),
        (15, "c.work", Some("work@tests/x.py:1")),
        (16, "first.work", None),
        (18, "dotted.work", None),
    ] {
        let r = uref("caller", name, ReferenceKind::Edge(EdgeKind::Calls), "tests/main.py", Language::Python, line);
        if target.is_some() {
            assert!(resolver.admits(&r, &ctx), "{name}");
        }
        let found = resolver.resolve_via_import(&r, &ctx);
        assert_eq!(
            found.map(|f| (f.target_node_id, f.resolved_by, f.confidence)),
            target.map(|id| (id.to_owned(), ResolvedBy::Import, 0.85)),
            "{name}"
        );
    }
}

#[test]
fn zut_rule_70_earlier_function_reads_later_module_load_unless_shadowed() {
    let source = "def run():\n    m.work()\ndef shadow(m):\n    m.work()\nm.work()\ns = importlib.util.spec_from_file_location('task', 'task.py')\nm = importlib.util.module_from_spec(s)\nrun()\n";
    let mut run = python_decl(NodeKind::Function, "run", "main.py", 1, "run");
    run.end_line = 2;
    let mut shadow = python_decl(NodeKind::Function, "shadow", "main.py", 3, "shadow");
    shadow.end_line = 4;
    let ctx = project(
        &[("main.py", source), ("pkg/task.py", "def work(): pass")],
        vec![
            run,
            shadow,
            python_decl(NodeKind::Function, "work", "pkg/task.py", 1, "work"),
        ],
    );
    let resolver = JsImportResolver::new();
    for (line, target) in [(2, Some("work@pkg/task.py:1")), (4, None), (5, None)] {
        let r = uref(
            "caller",
            "m.work",
            ReferenceKind::Edge(EdgeKind::Calls),
            "main.py",
            Language::Python,
            line,
        );
        assert!(resolver.admits(&r, &ctx));
        let found = resolver.resolve_via_import(&r, &ctx);
        assert_eq!(
            found.map(|f| (f.target_node_id, f.resolved_by, f.confidence)),
            target.map(|id| (id.to_owned(), ResolvedBy::Import, 0.85)),
            "line {line}"
        );
    }
}

#[test]
fn zut_rule_70_loaded_alias_respects_binding_order_and_parameter_shadowing() {
    let source = "m.work()\ns = importlib.util.spec_from_file_location('unused', 'task.py')\nm = importlib.util.module_from_spec(s)\ndef f(m):\n    m.work()\nm.work()\nm = other\nm.work()\n";
    let mut shadow = python_decl(NodeKind::Function, "f", "main.py", 4, "f");
    shadow.end_line = 5;
    let ctx = project(
        &[("main.py", source), ("pkg/task.py", "def work(): pass")],
        vec![shadow, python_decl(NodeKind::Function, "work", "pkg/task.py", 1, "work")],
    );
    let resolver = JsImportResolver::new();
    for (line, target) in [(1, None), (5, None), (6, Some("work@pkg/task.py:1")), (8, None)] {
        let r = uref("caller", "m.work", ReferenceKind::Edge(EdgeKind::Calls), "main.py", Language::Python, line);
        assert_eq!(
            resolver.resolve_via_import(&r, &ctx).map(|f| f.target_node_id).as_deref(),
            target,
            "line {line}"
        );
    }
}
