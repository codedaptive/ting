// codechi:test rit
use super::module_path::module_path;
use ::resolve_base::context::MemoryContext;

#[test]
fn language_and_extension_choose_the_reader() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\n");
    ctx.add_file("src/a.rs", "");
    ctx.add_file("pkg/__init__.py", "");
    ctx.add_file("pkg/mod.py", "");
    let rows: &[(&str, &str, Option<(&str, Option<&str>, Option<&str>)>)] = &[
        ("src/a.rs", "rust", Some(("crate::a", Some("app"), Some("src/lib.rs")))),
        ("pkg/mod.py", "python", Some(("pkg.mod", None, None))),
        ("pkg/mod.py", "rust", None),
        ("src/a.rs", "python", None),
        ("src/a.rs", "go", None),
    ];
    for &(file, language, expected) in rows {
        let got = module_path(&ctx, file, language).unwrap();
        let got = got.as_ref().map(|m| (m.module_path.as_str(), m.crate_name.as_deref(), m.parent.as_deref()));
        assert_eq!(got, expected, "{language}: {file}");
    }
}
