use resolve_base_model::context::MemoryContext;
use resolve_base_modules::build_python_module_index;

#[test]
fn roots_and_packages() {
    let mut ctx = MemoryContext::default();
    for file in [
        "p/__init__.py",
        "p/m.py",
        "other/m.py",
        "loose/x.py",
        "p/sub/__init__.py",
    ] {
        ctx.add_file(file, "");
    }
    let index = build_python_module_index(&ctx);
    for (module, name, path) in [
        ("p.m", "", "p/m.py"),
        ("p", "m", "p/m.py"),
        (".", "m", "p/m.py"),
        ("p", "symbol", "p/__init__.py"),
        ("m", "", "other/m.py"),
        ("loose.x", "*", "loose/x.py"),
    ] {
        let site = index
            .import_site("p/main.py", 4, module, name, &["other".into()])
            .unwrap();
        assert_eq!((site.target.as_str(), site.line), (path, 4));
    }
    assert!(index.import_site("p/main.py", 1, "outside", "missing", &[]).is_none());
}
