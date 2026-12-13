use ::resolve_base_model::context::MemoryContext;
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_rust_modules::rust_module_path;

#[test]
fn module_paths_through_files_blocks_and_path_claims() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"my-app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\nmod inl { pub mod deep; }\nmod outer { #[path = \"p.rs\"] mod inner; }\n");
    ctx.add_file("src/a.rs", "pub mod b;\n");
    ctx.add_file("src/a/b.rs", "");
    ctx.add_file("src/inl/deep.rs", "");
    ctx.add_file("src/outer/p.rs", "");
    ctx.add_file("src/main.rs", "mod cli;\n");
    ctx.add_file("src/cli.rs", "");
    ctx.add_file("src/orphan.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let rows: &[(&str, Option<(&str, Option<&str>, Option<&str>)>)] = &[
        ("src/lib.rs", Some(("crate", Some("my_app"), None))),
        ("src/a/b.rs", Some(("crate::a::b", Some("my_app"), Some("src/a.rs")))),
        ("src/inl/deep.rs", Some(("crate::inl::deep", Some("my_app"), Some("src/lib.rs")))),
        ("src/outer/p.rs", Some(("crate::outer::inner", Some("my_app"), Some("src/lib.rs")))),
        ("src/cli.rs", Some(("crate::cli", None, Some("src/main.rs")))),
        ("src/a/new.rs", Some(("crate::a::new", Some("my_app"), Some("src/a.rs")))),
        ("src/orphan.rs", None),
    ];
    for &(file, expected) in rows {
        let got = rust_module_path(file, cx);
        let got = got.as_ref().map(|m| (m.module_path.as_str(), m.crate_name.as_deref(), m.parent.as_deref()));
        assert_eq!(got, expected, "{file}");
    }
}

#[test]
fn lib_name_sets_the_lib_root_crate_name() {
    for (manifest, expected) in [
        ("[package]\nname = \"axum-core\"\n[lib]\nname = \"other\"\n", "other"),
        ("[package]\nname = \"axum-core\"\n", "axum_core"),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("Cargo.toml", manifest);
        ctx.add_file("src/lib.rs", "");
        let memo = RustMemo::default();
        let path = rust_module_path("src/lib.rs", RustCx { ctx: &ctx, memo: &memo });
        assert_eq!(path.as_ref().and_then(|m| m.crate_name.as_deref()), Some(expected), "{manifest}");
    }
}
