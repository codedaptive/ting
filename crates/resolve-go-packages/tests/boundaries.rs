use resolve_base_model::context::MemoryContext;
use resolve_go_packages::*;
use resolve_language_fake::graph_node;
use shared_model::{Language, NodeKind};
use std::rc::Rc;

#[test]
fn package_types() {
    assert_eq!(go_package_dir("a.go"), ".");
    assert_eq!(go_package_dir("/a.go"), "/");
    assert_eq!(go_package_dir(r"pkg\a.go"), "pkg");
    for kind in [NodeKind::Struct, NodeKind::Interface, NodeKind::TypeAlias] {
        assert!(is_go_type_kind(kind));
    }
    assert!(!is_go_type_kind(NodeKind::Class));
    let mut ctx = MemoryContext::default();
    for (id, file, language, kind) in [
        ("here", "pkg/a.go", Language::Go, NodeKind::Struct),
        ("there", "a.go", Language::Go, NodeKind::Struct),
        ("method", "pkg/a.go", Language::Go, NodeKind::Method),
        ("foreign", "pkg/a.rs", Language::Rust, NodeKind::Struct),
    ] {
        let mut n = graph_node(id, file, language);
        n.kind = kind;
        ctx.add_node(n);
    }
    let types = go_package_types(&ctx, "run", "pkg");
    assert_eq!(types.len(), 1);
    assert_eq!(types[0].id, "here");
}

#[test]
fn imported_packages() {
    let mut ctx = MemoryContext::default();
    let p = GoPackages::default();
    assert!(GoPackages::default().nearest_module(&ctx, "").is_none());
    assert!(p.lines(&ctx, "missing").is_none());
    assert!(p.imports(&ctx, "missing").is_empty());
    let file = "cmd/a.go";
    ctx.add_file("go.mod", "module example.org/p\n");
    ctx.add_file(file, "package main\r\nimport lib \"example.org/p/sub\"\nimport \"fmt\"\n");
    let lines = p.lines(&ctx, file).unwrap();
    assert_eq!(lines[0], "package main");
    assert_eq!(lines[3], "");
    assert_eq!(p.modules(&ctx).len(), 1);
    assert!(Rc::ptr_eq(&p.modules(&ctx), &p.modules(&ctx)));
    assert_eq!(p.nearest_module(&ctx, "cmd").unwrap().module_path, "example.org/p");
    assert!(Rc::ptr_eq(&p.imports(&ctx, file), &p.imports(&ctx, file)));
    assert_eq!(p.package_dir(&ctx, "example.org/p/sub", file).as_deref(), Some("sub"));
    assert_eq!(p.package_dir(&ctx, "fmt", file), None);
    let find = |name| go_import_package_dir(&ctx, &p, name, file);
    assert_eq!(find("other"), None);
    assert_eq!(find("fmt"), Some(None));
    assert_eq!(find("lib"), Some(Some("sub".into())));
}

#[test]
fn bare_types() {
    let mut ctx = MemoryContext::default();
    let p = GoPackages::default();
    ctx.add_file("go.mod", "module p");
    let file = "cmd/main.go";
    ctx.add_file(file, "import . \"p/lib\"\nimport . \"remote\"\ntype Local int\nimport . \"p/late\"");
    for (dir, name) in [("cmd", "Own"), ("lib", "Own"), ("lib", "Other")] {
        let mut n = graph_node(&format!("{dir}-{name}"), &format!("{dir}/t.go"), Language::Go);
        n.kind = NodeKind::Struct;
        n.name = name.into();
        ctx.add_node(n);
    }
    let dots = p.dot_imports(&ctx, file);
    assert_eq!(dots.dirs, ["lib"]);
    assert!(dots.outside);
    for name in ["Local", "private", "Own"] {
        assert_eq!(p.bare_type_dir(&ctx, name, file).as_deref(), Some("cmd"));
    }
    assert_eq!(p.bare_type_dir(&ctx, "Other", file).as_deref(), Some("lib"));
    assert_eq!(p.bare_type_dir(&ctx, "Unknown", file), None);
}
