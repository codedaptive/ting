// codechi:test rit
use super::is_rust_target_root::is_rust_target_root;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_crates_target_files_are_roots() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"kit\"]\n");
    ctx.add_disk_file("kit/Cargo.toml", "[package]\nname = \"kit\"\n[[bin]]\npath = \"crates/core/main.rs\"\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    for root in ["kit/src/lib.rs", "kit/src/bin/x.rs", "kit/tests/it/main.rs", "kit/build.rs", "kit/crates/core/main.rs"] {
        assert!(is_rust_target_root(root, cx), "{root}");
    }
    for file in ["kit/src/a.rs", "kit/src/bin/x/y.rs", "kit/tests/support/mod.rs"] {
        assert!(!is_rust_target_root(file, cx), "{file}");
    }
    assert!(is_rust_target_root("loose/lib.rs", cx));
    assert!(!is_rust_target_root("loose/a.rs", cx));
}

/// Fork 4fdda779: an explicitly placed example is a target root.
#[test]
fn is_rust_target_root_fork_example_path() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[[example]]\nname = \"x\"\npath = \"demos/x.rs\"\n");
    let memo = RustMemo::default();
    assert_eq!(is_rust_target_root("demos/x.rs", RustCx { ctx: &ctx, memo: &memo }), true);
}

/// Fork 4fdda779: an explicitly placed test is a target root.
#[test]
fn is_rust_target_root_fork_test_path() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[[test]]\nname = \"x\"\npath = \"demos/x.rs\"\n");
    let memo = RustMemo::default();
    assert_eq!(is_rust_target_root("demos/x.rs", RustCx { ctx: &ctx, memo: &memo }), true);
}

/// Fork 4fdda779: an explicitly placed bench is a target root.
#[test]
fn is_rust_target_root_fork_bench_path() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[[bench]]\nname = \"x\"\npath = \"demos/x.rs\"\n");
    let memo = RustMemo::default();
    assert_eq!(is_rust_target_root("demos/x.rs", RustCx { ctx: &ctx, memo: &memo }), true);
}
