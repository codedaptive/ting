// codechi:test rit
//! Unit tests (zut_) and integration tests (the `integration` module) for the callable-trait distinction between
//! outside and project traits.

use super::is_rust_trait_callable;
use crate::rust::{RustCx, RustMemo};
use crate::test_support::rust_project;
use ::resolve_base::test_support::{declared, source_ref};
use ::shared::{EdgeKind, ReferenceKind};

#[test]
fn zut_outside_trait_without_a_project_declaration_is_callable() {
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::node;
    use ::shared::{Language, NodeKind};

    let mut ctx = MemoryContext::default();
    let caller = "fn f(s: S) { s.m(); }\n";
    ctx.add_file("src/caller.rs", caller);
    ctx.add_file("src/owner.rs", "impl External for S {\n fn m(&self) {}\n}\n");
    let sample = node("external-m", NodeKind::Method, "m", "S::m", "src/owner.rs", Language::Rust, 2);
    ctx.add_node(sample.clone());
    let r = source_ref(caller, "s.m()", "m", "f", "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
    let memo = RustMemo::default();
    assert!(is_rust_trait_callable("External", &r, &sample, RustCx { ctx: &ctx, memo: &memo }));
}

#[test]
fn zut_unimported_project_trait_is_not_callable() {
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::node;
    use ::shared::{Language, NodeKind};

    let mut ctx = MemoryContext::default();
    let caller = "fn f(s: S) { s.m(); }\n";
    ctx.add_file("src/caller.rs", caller);
    ctx.add_file("src/owner.rs", "impl Project for S {\n fn m(&self) {}\n}\n");
    ctx.add_file("src/traits.rs", "pub trait Project { fn m(&self); }\n");
    ctx.add_node(node("project", NodeKind::Trait, "Project", "Project", "src/traits.rs", Language::Rust, 1));
    let sample = node("project-m", NodeKind::Method, "m", "S::m", "src/owner.rs", Language::Rust, 2);
    ctx.add_node(sample.clone());
    let r = source_ref(caller, "s.m()", "m", "f", "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
    let memo = RustMemo::default();
    assert!(!is_rust_trait_callable("Project", &r, &sample, RustCx { ctx: &ctx, memo: &memo }));
}

mod integration {
    use super::*;

    fn callable(name: &str, caller: &str) -> bool {
        let owner = "pub struct S;\nimpl External for S {\n fn m(&self) {}\n}\n";
        let ctx = rust_project(&[
            ("src/owner.rs", owner),
            ("src/traits.rs", "pub trait Project { fn m(&self); }\n"),
            ("src/caller.rs", caller),
        ]);
        let memo = RustMemo::default();
        let cx = RustCx { ctx: &ctx, memo: &memo };
        let sample = declared(&ctx, "src/owner.rs", "m");
        let from = declared(&ctx, "src/caller.rs", "f");
        let r = source_ref(caller, "s.m()", "m", &from.id, "src/caller.rs", ReferenceKind::Edge(EdgeKind::Calls));
        is_rust_trait_callable(name, &r, &sample, cx)
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_outside_trait_is_callable_without_import() {
        assert!(callable("External", "fn f(s: S) { s.m(); }\n"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_project_trait_not_in_scope_is_not_callable() {
        assert!(!callable("Project", "fn f(s: S) { s.m(); }\n"));
    }

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_imported_project_trait_is_callable() {
        assert!(callable("Project", "use crate::traits::Project;\nfn f(s: S) { s.m(); }\n"));
    }
}
