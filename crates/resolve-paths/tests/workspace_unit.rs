use ::resolve_base_model::context::MemoryContext;
use resolve_paths::workspace_unit;

#[test]
fn a_files_cargo_crate_or_javascript_package() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[workspace]\nmembers = [\"crates/core\"]\n[package]\nname = \"root\"\n");
    ctx.add_file("crates/core/Cargo.toml", "[package]\nname = \"core\"\n");
    ctx.add_file("package.json", "{\"workspaces\": [\"web/*\"]}");
    ctx.add_file("web/ui/package.json", "{\"name\": \"ui\"}");
    let rows: &[(&str, Option<&str>)] = &[
        ("crates/core/src/lib.rs", Some("crates/core")),
        ("src/main.rs", Some("")),
        ("web/ui/index.ts", Some("web/ui")),
        ("tools/run.js", Some("")),
        ("crates/core/README.md", Some("crates/core")),
        ("web/ui/build.rs", Some("web/ui")),
    ];
    for &(file, expected) in rows {
        assert_eq!(workspace_unit(&ctx, file).as_deref(), expected, "{file}");
    }
}
