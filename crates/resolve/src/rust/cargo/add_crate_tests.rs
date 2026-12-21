// codechi:test zut
use super::add_crate::add_crate;
use super::graph_build::GraphBuild;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_manifest_with_a_package_name_adds_its_crate_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("kit/Cargo.toml", "[package]\nname = \"my-kit\"\n[[bin]]\npath = \"./tools/../main.rs\"\n");
    ctx.add_disk_file("bare/Cargo.toml", "[workspace]\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut build = GraphBuild::default();
    assert!(add_crate(cx, "kit", &mut build));
    assert!(add_crate(cx, "kit", &mut build));
    assert!(!add_crate(cx, "bare", &mut build));
    assert!(!add_crate(cx, "none", &mut build));
    assert_eq!(build.queue, ["kit"]);
    assert_eq!(build.graph.crates["kit"].bins, ["kit/main.rs"]);
    assert_eq!(build.by_name.get("my_kit").map(|d| d.as_str()), Some("kit"));
}

#[test]
fn the_crate_is_named_by_its_lib_name_and_found_by_its_package() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("core/Cargo.toml", "[package]\nname = \"axum-core\"\n[lib]\nname = \"other\"\n");
    let memo = RustMemo::default();
    let mut build = GraphBuild::default();
    assert!(add_crate(RustCx { ctx: &ctx, memo: &memo }, "core", &mut build));
    assert_eq!(build.graph.crates["core"].name, "other");
    assert_eq!(build.graph.crates["core"].package, "axum_core");
    assert_eq!(build.by_name.get("axum_core").map(String::as_str), Some("core"));
    assert!(!build.by_name.contains_key("other"));
}

fn target_build(manifest: &str) -> GraphBuild {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", manifest);
    let memo = RustMemo::default();
    let mut build = GraphBuild::default();
    assert!(add_crate(RustCx { ctx: &ctx, memo: &memo }, "", &mut build));
    build
}

/// Fork 4fdda779: a library target escaping the project is excluded from the crate graph.
#[test]
fn add_crate_fork_excludes_escaping_library() {
    let build = target_build("[package]\nname = \"app\"\n[lib]\npath = \"../x/lib.rs\"\n[[bin]]\npath = \"../outside/main.rs\"\n[[bin]]\npath = \"tools/main.rs\"\n");
    assert_eq!(build.graph.crates[""].lib.as_deref(), None);
}

/// Fork 4fdda779: escaping binaries are excluded while in-project binaries remain.
#[test]
fn add_crate_fork_excludes_escaping_binary() {
    let build = target_build("[package]\nname = \"app\"\n[lib]\npath = \"../x/lib.rs\"\n[[bin]]\npath = \"../outside/main.rs\"\n[[bin]]\npath = \"tools/main.rs\"\n");
    assert_eq!(build.graph.crates[""].bins, ["tools/main.rs"]);
}

/// Fork 4fdda779: an absolute library target is excluded from the crate graph.
#[test]
fn add_crate_fork_excludes_absolute_library() {
    let build = target_build("[package]\nname = \"app\"\n[lib]\npath = \"/outside/lib.rs\"\n");
    assert_eq!(build.graph.crates[""].lib.as_deref(), None);
}

/// Fork 4fdda779: an absolute binary target is excluded from the crate graph.
#[test]
fn add_crate_fork_excludes_absolute_binary() {
    let build = target_build("[package]\nname = \"app\"\n[[bin]]\npath = \"/outside/main.rs\"\n[[bin]]\npath = \"tools/main.rs\"\n");
    assert_eq!(build.graph.crates[""].bins, ["tools/main.rs"]);
}
