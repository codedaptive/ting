// codechi:test rit
use super::rust_crate_graph_of_tests::workspace;
use super::rust_project_crates::rust_project_crates;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

/// A workspace whose member `core` is package `axum-core` with `[lib] name = "other"`, and a member `a` that depends
/// on it by path and on `serde` from outside.
pub(super) fn lib_name_workspace() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"a\", \"core\"]\n");
    ctx.add_disk_file("core/Cargo.toml", "[package]\nname = \"axum-core\"\n[lib]\nname = \"other\"\n");
    ctx.add_disk_file("a/Cargo.toml", "[package]\nname = \"a\"\n[dependencies]\naxum-core = { path = \"../core\" }\nserde = \"1\"\n");
    ctx
}

#[test]
fn the_workspace_members_are_the_projects_crates() {
    for (ctx, expected) in [
        (workspace(), vec!["app", "examples", "facade", "helper"]),
        (lib_name_workspace(), vec!["a", "other"]),
    ] {
        let memo = RustMemo::default();
        let crates = rust_project_crates(RustCx { ctx: &ctx, memo: &memo });
        let names: Vec<&str> = crates.iter().map(|c| c.as_str()).collect();
        assert_eq!(names, expected);
    }
}
