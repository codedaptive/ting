// codechi:test rit
use super::rust_declaring_parent::rust_declaring_parent;
use super::rust_file_module::rust_file_module;
use super::rust_module::RustModule;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

#[test]
fn each_kind_of_module_steps_to_its_declaring_module() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\nmod inl { pub mod deep; }\n#[path = \"x/real.rs\"] mod shim;\n");
    ctx.add_file("src/main.rs", "mod cli;\n");
    ctx.add_file("src/a.rs", "pub mod b;\n");
    ctx.add_file("src/a/b.rs", "");
    ctx.add_file("src/cli.rs", "");
    ctx.add_file("src/inl/deep.rs", "");
    ctx.add_file("src/x/real.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let block = RustModule { file: "src/lib.rs".into(), dir: "src/inl".into(), block: Some(0), root: false, alt: None };
    let rows: &[(&str, RustModule, Option<(&str, &str, Option<usize>)>)] = &[
        ("plain file", rust_file_module("src/a/b.rs", cx), Some(("b", "src/a.rs", None))),
        ("declared by main beside lib", rust_file_module("src/cli.rs", cx), Some(("cli", "src/main.rs", None))),
        ("#[path] file", rust_file_module("src/x/real.rs", cx), Some(("shim", "src/lib.rs", None))),
        ("inline block", block, Some(("inl", "src/lib.rs", None))),
        ("inline owner", rust_file_module("src/inl/deep.rs", cx), Some(("deep", "src/lib.rs", Some(0)))),
        ("new file, no owner on disk", rust_file_module("src/net/http.rs", cx), Some(("http", "src/net.rs", None))),
        ("undeclared file", rust_file_module("src/fresh.rs", cx), Some(("fresh", "src/lib.rs", None))),
        ("crate root", rust_file_module("src/lib.rs", cx), None),
    ];
    for (case, m, expected) in rows {
        let got = rust_declaring_parent(m, cx);
        let got = got.as_ref().map(|(name, up)| (name.as_str(), up.file.as_str(), up.block));
        assert_eq!(got, *expected, "{case}");
    }
}
