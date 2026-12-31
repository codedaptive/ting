// codechi:test rit
use super::{python_module_class, PythonDefKind};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:28347-28373. MemoryContext supplies the node index.
#[test]
fn zut_module_class_relative_absolute_stub_and_init() {
    let mut ctx = MemoryContext::default();
    let a = node("a", NodeKind::Class, "A", "A", "src/pkg/a.py", Language::Python, 1);
    let core = node("core", NodeKind::Class, "Core", "Core", "src/core.pyi", Language::Python, 1);
    let init = node("init", NodeKind::Class, "Init", "Init", "src/pkg/sub/__init__.py", Language::Python, 1);
    for n in [&a, &core, &init] { ctx.add_node(n.clone()); }
    assert_eq!(python_module_class(".a", "A", "src/pkg/use.py", &ctx, PythonDefKind::Class), Some(a.clone()));
    assert_eq!(python_module_class("..core", "Core", "src/pkg/use.py", &ctx, PythonDefKind::Class), Some(core));
    assert_eq!(python_module_class("pkg.sub", "Init", "use.py", &ctx, PythonDefKind::Class), Some(init));
    assert_eq!(python_module_class("pkg.a", "A", "use.py", &ctx, PythonDefKind::Class), Some(a));
}

#[test]
fn zut_module_class_requires_unique_matching_kind_and_module_level_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("a", NodeKind::Class, "A", "A", "src/pkg/a.py", Language::Python, 1));
    ctx.add_node(node("b", NodeKind::Class, "A", "A", "lib/pkg/a.py", Language::Python, 1));
    ctx.add_node(node("f", NodeKind::Function, "make", "Outer::make", "src/pkg/a.py", Language::Python, 1));
    assert_eq!(python_module_class("pkg.a", "A", "use.py", &ctx, PythonDefKind::Class), None);
    assert_eq!(python_module_class("pkg.a", "make", "use.py", &ctx, PythonDefKind::Function), None);
    assert_eq!(python_module_class("...a", "A", "use.py", &ctx, PythonDefKind::Class), None);
}
