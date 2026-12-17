// codechi:test rit
use super::go_framework::GoFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        let source = "r.Get(\"/a\", a)\nr.Post(\"/b\", b)";
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = GoFramework.extract("main.go", source);
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert!(result.nodes.len() >= 2);
        let timestamp = result.nodes[0].updated_at;
        assert!((before..=after).contains(&timestamp));
        assert!(result.nodes.iter().all(|node| node.updated_at == timestamp));
    }

    // Fork go.ts:103-167.
    #[test]
    fn zit_extract_exposes_go_routes() {
        let result = GoFramework.extract("main.go", "r.Get(\"/hello\", handler)");
        assert_eq!(result.nodes.len(), 1);
        assert_eq!(result.nodes[0].id, "route:main.go:1:GET:/hello");
        assert_eq!(result.references.len(), 1);
        assert_eq!(result.references[0].reference_name, "handler");
    }
}

// Fork go.ts:13-15.
#[test]
fn zut_name_is_go() {
    assert_eq!(GoFramework.name(), "go");
}

// Fork go.ts:15.
#[test]
fn zut_language_is_go_only() {
    assert_eq!(GoFramework.languages(), Some(&[Language::Go][..]));
}

// Fork go.ts:19-22.
#[test]
fn zut_go_mod_detects_without_indexed_go_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/m\n");
    assert_eq!(GoFramework.detect(&ctx), Ok(true));
}

// Fork go.ts:19-20: `if (goMod)` is false for an empty file, so an empty go.mod alone does not detect.
#[test]
fn zut_empty_go_mod_without_go_files_does_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "");
    assert_eq!(GoFramework.detect(&ctx), Ok(false));
}

// Fork go.ts:24-26.
#[test]
fn zut_indexed_go_file_detects_without_go_mod() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("cmd/server/main.go", "package main");
    assert_eq!(GoFramework.detect(&ctx), Ok(true));
}

// Fork go.ts:17-27.
#[test]
fn zut_unrelated_files_do_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.go.txt", "");
    ctx.add_disk_file("nested/go.mod", "module example");
    assert_eq!(GoFramework.detect(&ctx), Ok(false));
}

// Fork go.ts:29-101; this port does not implement resolution patterns.
#[test]
fn zut_handler_resolution_is_not_ported() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.go", "package main");
    ctx.add_node(node("handler", NodeKind::Function, "UserHandler", "UserHandler", "main.go", Language::Go, 2));
    let r = uref("caller", "UserHandler", ReferenceKind::Edge(EdgeKind::Calls), "main.go", Language::Go, 1);
    assert!(GoFramework.resolve(&r, &ctx, &RustMemo::default()).is_none());
}
