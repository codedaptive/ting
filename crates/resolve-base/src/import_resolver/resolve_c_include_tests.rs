// codechi:test rit
//! `JsImportResolver::resolve_c_include`: the sibling header first, then the import path resolver
//! (import-resolver.ts:3200-3239).

use super::JsImportResolver;
use crate::context::MemoryContext;
use crate::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn file(ctx: &mut MemoryContext, path: &str, id: &str, language: Language) {
    ctx.add_file(path, "");
    let name = path.rsplit('/').next().unwrap();
    ctx.add_node(node(id, NodeKind::File, name, name, path, language, 1));
}

/// The target id and confidence of an include of `name` from `from`.
fn include(ctx: &MemoryContext, name: &str, from: &str, language: Language) -> Option<(String, f64)> {
    let r = uref("caller", name, ReferenceKind::Edge(EdgeKind::Imports), from, language, 1);
    JsImportResolver::new().resolve_c_include(&r, ctx).map(|found| (found.target_node_id, found.confidence))
}

#[test]
fn a_sibling_path_is_normalized_before_lookup() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "src/common/args.h", "args", Language::Cpp);
    let found = include(&ctx, "../common/./args.h", "src/app/main.cpp", Language::Cpp);
    assert_eq!(found, Some(("args".into(), 0.92)));
}

#[test]
fn an_including_file_at_the_root_finds_a_root_sibling() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "config.h", "config", Language::C);
    assert_eq!(include(&ctx, "config.h", "main.c", Language::C), Some(("config".into(), 0.92)));
}

#[test]
fn a_header_found_with_an_added_extension_links_at_the_lower_confidence() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "include/net/socket.hpp", "socket", Language::Cpp);
    let found = include(&ctx, "net/socket", "app/main.cpp", Language::Cpp);
    assert_eq!(found, Some(("socket".into(), 0.9)));
}

#[test]
fn a_file_node_named_alike_at_another_path_is_not_the_target() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("include/foo.h", "");
    file(&mut ctx, "other/foo.h", "elsewhere", Language::C);
    assert_eq!(include(&ctx, "foo.h", "app/main.c", Language::C), None);
}

#[test]
fn a_standard_header_is_not_linked() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "include/vector", "vector", Language::Cpp);
    assert_eq!(include(&ctx, "vector", "app/main.cpp", Language::Cpp), None);
}
