//! Builds the indexed Rust fixture for Xiu's CLI and MCP tests. Only Module-path rows pass a `Cargo.toml` (it reads the
//! crate name there). Without it every file is Rust, which Ting parses, so none is `not-indexed` (SPEC rule 46).

/// Writes, commits and indexes a Rust repo; `manifest` adds a `Cargo.toml`, which is not in a language Ting parses.
pub(super) fn fixture(manifest: bool) -> ::shared::test_support::TempDir {
    let dir = ::shared::test_support::TempDir::new("server-xiu-b-c");
    let root = dir.path.as_path();
    ::shared::test_repo::git(root, &["init", "-q"]);
    std::fs::create_dir_all(root.join("src")).unwrap();
    if manifest {
        std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"xiu-example\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    }
    std::fs::write(root.join("src/lib.rs"), concat!(
        "pub mod a;\n",
        "use crate::a::double;\n",
        "use std::collections::{HashMap, HashSet};\n",
        "pub fn caller() -> i32 { double(3) }\n",
        "fn owner() { helper(); }\n",
        "fn helper() {}\n",
        "pub fn bound(x: i32) -> i32 { let y = x; y }\n",
    )).unwrap();
    std::fs::write(root.join("src/a.rs"), "pub fn double(x: i32) -> i32 { x * 2 }\n").unwrap();
    ::shared::test_repo::git(root, &["add", "-A"]);
    ::shared::test_repo::git(root, &["commit", "-q", "-m", "base"]);
    let built = ::index_project::build_project_index(root, &::store::location::database_path(root),
        &::index_types::IndexOptions { threads: 1, ..Default::default() }, std::time::Duration::ZERO,
        &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");
    dir
}
