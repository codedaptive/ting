// codechi:test rit
use super::rust_path_decl::RustPathDecl;
use super::rust_path_loaders::rust_path_loaders;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

// fork 4fdda779 name-matcher.ts:10255-10269
#[test]
fn zut_unplaced_rust_file_has_its_loaders() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;");
    ctx.add_file("src/x/other.rs", "");
    let memo = RustMemo::default();
    assert_eq!(rust_path_loaders("src/x/other.rs", RustCx { ctx: &ctx, memo: &memo }).as_ref(), &vec![
        RustPathDecl { file: "src/lib.rs".into(), at: 23, name: "foo".into(), target: Some("src/x/other.rs".into()) },
    ]);
}

// fork 4fdda779 name-matcher.ts:10255-10269
#[test]
fn zut_non_rust_and_name_placed_files_have_no_loaders() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod a;\n#[path = \"a.rs\"] mod alias;\n#[path = \"x.txt\"] mod text;");
    ctx.add_file("src/a.rs", "");
    ctx.add_file("src/x.txt", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert!(rust_path_loaders("src/a.rs", cx).is_empty());
    assert!(rust_path_loaders("src/x.txt", cx).is_empty());
    assert!(rust_path_loaders("src/no.rs", cx).is_empty());
}
