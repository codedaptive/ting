// codechi:test rit
//! `GoPackageReader::package_of` over temp files, and the lookup it feeds (symbol-lookup-go-packages.test.ts
//! "codegraph_node and the CLI lookup agree", the `lookupSymbolNodes` half).

use std::fs;
use std::path::PathBuf;

use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::go_package::GoPackageReader;
use crate::graph::symbol_lookup::lookup_symbol_nodes;
use crate::graph::test_support::node;
use crate::graph::test_support::FakeLookupHost;

/// A fresh folder under the temp dir; the test that makes it removes it.
fn temp_project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-go-package-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("binding")).unwrap();
    fs::write(
        dir.join("context.go"),
        "// Package gin is the root.\npackage gin\n\ntype Context struct{}\n",
    )
    .unwrap();
    fs::write(dir.join("binding/binding.go"), "package binding\n").unwrap();
    fs::write(dir.join("notes.txt"), "no clause here\n").unwrap();
    dir
}

#[test]
fn reads_each_files_clause_and_declares_nothing_outside_the_root() {
    let dir = temp_project("read");
    let reader = GoPackageReader::new(&dir);
    assert_eq!(reader.package_of("context.go").as_deref(), Some("gin"));
    assert_eq!(
        reader.package_of("binding/binding.go").as_deref(),
        Some("binding")
    );
    assert_eq!(reader.package_of("notes.txt"), None);
    assert_eq!(reader.package_of("missing.go"), None);
    assert_eq!(reader.package_of("../context.go"), None);
    assert_eq!(reader.package_of("/etc/hosts"), None);
    // Cached: a changed file still reads as it did.
    fs::write(dir.join("context.go"), "package other\n").unwrap();
    assert_eq!(reader.package_of("context.go").as_deref(), Some("gin"));
    fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_symlink_out_of_the_root_declares_nothing() {
    let dir = temp_project("link");
    let outside = temp_project("outside");
    std::os::unix::fs::symlink(outside.join("context.go"), dir.join("escape.go")).unwrap();
    assert_eq!(GoPackageReader::new(&dir).package_of("escape.go"), None);
    fs::remove_dir_all(&dir).unwrap();
    fs::remove_dir_all(&outside).unwrap();
}

#[test]
fn a_root_package_resolves_through_the_reader() {
    let dir = temp_project("lookup");
    let go = Language::Go;
    let host = FakeLookupHost::new(vec![
        node(
            "next",
            K::Method,
            "Next",
            "Context::Next",
            "context.go",
            go,
            6,
        ),
        node(
            "other",
            K::Method,
            "Next",
            "Context::Next",
            "binding/binding.go",
            go,
            3,
        ),
    ]);
    let reader = GoPackageReader::new(&dir);
    let of = |p: &str| reader.package_of(p);
    let r = lookup_symbol_nodes(&host, "gin.Context.Next", Some(&of));
    let ids: Vec<&str> = r.nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["next"]);
    assert!(lookup_symbol_nodes(&host, "gin.Context.Next", None)
        .nodes
        .is_empty());
    fs::remove_dir_all(&dir).unwrap();
}
