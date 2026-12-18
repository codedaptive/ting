// codechi:test rit
//! Sibling tests of `rust_trait_in_scope`: a project trait's impl is callable where the trait is imported (or in its
//! own file). With no qualifying glob, a trait the call's file neither imports nor declares is out of scope;
//! an import under another name still makes the trait's methods callable. A `super` glob also covers trait files in
//! the call file's directory and its parent, matching the fork's file-based approximation.

use super::rust_trait_in_scope::rust_trait_in_scope;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SHAPES: &str = "pub trait Shape {\n    fn area(&self) -> u8 {\n        1\n    }\n}\n";

/// Whether `Shape` is in scope for a call in `src/lib.rs` written as `lib`, to `Shape`'s `area` in `src/shapes.rs`.
fn in_scope(lib: &str) -> bool {
    let ctx = rust_project(&[("src/lib.rs", lib), ("src/shapes.rs", SHAPES)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/shapes.rs", "area");
    let from = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        lib,
        "area()",
        "area",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    rust_trait_in_scope("Shape", &r, &target, cx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_the_call_site_file_imports_is_in_scope() {
    assert!(in_scope(
        "pub mod shapes;\nuse crate::shapes::Shape;\npub fn run() {\n    area();\n}\n"
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_the_call_site_file_does_not_import_is_out_of_scope() {
    assert!(!in_scope(
        "pub mod shapes;\npub fn run() {\n    area();\n}\n"
    ));
}

/// Guard (renamed import): `use … Shape as S` still brings the trait into scope, so its methods are callable where it is
/// imported, under whatever name it is bound to.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_imported_under_another_name_is_still_in_scope_for_its_methods() {
    assert!(in_scope(
        "pub mod shapes;\nuse crate::shapes::Shape as S;\npub fn run() {\n    area();\n}\n"
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_trait_declared_in_the_call_site_file_is_in_scope() {
    let lib = "pub trait Shape {\n    fn area(&self) -> u8 {\n        1\n    }\n}\npub fn run() {\n    area();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", lib)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let target = declared(&ctx, "src/lib.rs", "area");
    let from = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        lib,
        "area();",
        "area",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_trait_in_scope("Shape", &r, &target, cx));
}

#[test]
fn zut_super_glob_sees_unimported_sibling_trait() {
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::node;
    use ::shared::{Language, NodeKind};

    let call = "mod tests {\n    use super::*;\n    fn run() { area(); }\n}\n";
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a/x.rs", call);
    ctx.add_file("src/a/y.rs", "pub trait Shape { fn area(&self); }\n");
    ctx.add_node(node("shape", NodeKind::Trait, "Shape", "Shape", "src/a/y.rs", Language::Rust, 1));
    let target = node("area", NodeKind::Method, "area", "Shape::area", "src/a/y.rs", Language::Rust, 1);
    let r = source_ref(call, "area()", "area", "run", "src/a/x.rs", ReferenceKind::Edge(EdgeKind::Calls));
    let memo = RustMemo::default();
    assert!(rust_trait_in_scope("Shape", &r, &target, RustCx { ctx: &ctx, memo: &memo }));
}

mod integration {
    use super::*;

    fn super_glob_sees(trait_file: &str) -> bool {
        let call = "mod tests {\n    use super::*;\n    fn run() { area(); }\n}\n";
        let ctx = rust_project(&[("src/a/x.rs", call), (trait_file, SHAPES)]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let target = declared(&ctx, trait_file, "area");
        let from = declared(&ctx, "src/a/x.rs", "run");
        let r = source_ref(call, "area()", "area", &from.id, "src/a/x.rs", ReferenceKind::Edge(EdgeKind::Calls));
        rust_trait_in_scope("Shape", &r, &target, cx)
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_super_glob_covers_a_trait_in_a_sibling_file() {
        assert!(super_glob_sees("src/a/y.rs"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_super_glob_covers_a_trait_in_the_parent_directory() {
        assert!(super_glob_sees("src/t.rs"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_super_glob_does_not_cover_an_unrelated_directory() {
        assert!(!super_glob_sees("src/other/t.rs"));
    }

    /// Precise module visibility, unlike the fork's file-based glob approximation at
    /// name-matcher.ts:10819 and :11567-11578.
    #[test]
    #[ignore = "fork bug, fix after parity: use-super glob"]
    fn zit_super_glob_leaves_an_unimported_sibling_files_trait_out_of_scope() {
        assert!(!super_glob_sees("src/a/y.rs"));
    }
}
